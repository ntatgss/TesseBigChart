//! Watchlist prices, kept current for the markets the visible sidebars show.
//!
//! Sidebars say which markets they need and whether they are on screen
//! (`set_demand`); the coordinator merges those needs by market, polls each source
//! once per round in a background thread, and feeds one shared ticker socket per streamed source. Quotes
//! land in a `WatchlistQuoteBook` the UI reads; a repaint callback fires when any
//! quote changes. Nothing here touches the database or the egui types.

mod book;
mod engine;
pub(in crate::service) mod provider;
mod quote_stream;

pub use book::WatchlistQuoteBook;
use degenview_market_core::lock::lock;
pub use engine::Config;
pub use provider::QuoteProvider;
#[cfg(test)]
pub use provider::Supply;

use crate::clock::now_ms;
use crate::model::alert::AlertProviderHealth;
use crate::service::venues;
use degenview_market::venue::streams::{QuoteStream, StreamTick};
use degenview_market_core::{DataSource, InstrumentId, VenueSymbol};
use engine::Engine;
use provider::LiveProvider;
use quote_stream::QuoteSocket;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How often the loop drains the tick inbox: a busy feed becomes a few updates
/// a second per product.
const TICK: Duration = Duration::from_millis(250);

#[derive(Clone)]
pub struct WatchlistQuoteCoordinator {
    inner: Arc<CoordinatorInner>,
}

struct CoordinatorInner {
    engine: Arc<Mutex<Engine>>,
    shutdown: Arc<AtomicBool>,
    start: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl WatchlistQuoteCoordinator {
    /// Starts the background loop. `repaint` is called (from that thread) whenever a
    /// quote changed.
    pub fn new(book: WatchlistQuoteBook, repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self::with_provider(
            book,
            repaint,
            Arc::new(LiveProvider::app()),
            Config::default(),
        )
    }

    pub fn with_provider(
        book: WatchlistQuoteBook,
        repaint: Arc<dyn Fn() + Send + Sync>,
        provider: Arc<dyn QuoteProvider>,
        config: Config,
    ) -> Self {
        let engine = Arc::new(Mutex::new(Engine::new(
            book.clone(),
            config,
            provider.as_ref(),
        )));
        let shutdown = Arc::new(AtomicBool::new(false));
        let start = {
            let (engine, shutdown) = (Arc::clone(&engine), Arc::clone(&shutdown));
            Arc::new(move || run(&engine, &book, provider.as_ref(), &repaint, &shutdown))
        };
        let coordinator = Self {
            inner: Arc::new(CoordinatorInner {
                engine,
                shutdown,
                start: Mutex::new(Some(start)),
            }),
        };
        coordinator.ensure_started();
        coordinator
    }

    /// Retain the launch inputs until a worker actually starts. A later sidebar
    /// refresh can recover from an OS thread limit during startup.
    fn ensure_started(&self) {
        let mut start = lock(&self.inner.start);
        if let Some(run) = start.clone()
            && std::thread::Builder::new().spawn(move || run()).is_ok()
        {
            *start = None;
        }
    }

    /// What `owner` (a window's sidebar) needs now. A hidden sidebar keeps its place
    /// but asks for nothing until it is visible again.
    pub fn set_demand(&self, owner: u64, instruments: Vec<InstrumentId>, visible: bool) {
        self.ensure_started();
        lock(&self.inner.engine).update(owner, instruments, visible, now_ms());
    }

    /// Like `set_demand`, for a workspace's sidebar. The demand also lapses when the
    /// sidebar stops asking for `SIDEBAR_LEASE_MS`: it asks on every frame it draws, so
    /// a background tab or a hidden or covered window stops costing requests by itself.
    pub fn set_sidebar_demand(&self, owner: u64, instruments: Vec<InstrumentId>, visible: bool) {
        self.ensure_started();
        lock(&self.inner.engine).update_leased(owner, instruments, visible, now_ms());
    }

    /// Drops a window's demand when it closes.
    pub fn release(&self, owner: u64) {
        lock(&self.inner.engine).release(owner, now_ms());
    }

    #[cfg(test)]
    pub fn has_subscriptions(&self) -> bool {
        lock(&self.inner.engine).has_subscriptions()
    }

    pub fn provider_health(&self) -> Vec<AlertProviderHealth> {
        lock(&self.inner.engine).provider_health()
    }
}

impl Drop for CoordinatorInner {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
    }
}

/// Keep the final tick per product while REST calls block the coordinator. A prior
/// reference price still matters to the engine even when the last tick omits it.
#[derive(Default)]
struct TickInbox {
    latest: HashMap<VenueSymbol, StreamTick>,
}

impl TickInbox {
    fn push(&mut self, key: VenueSymbol, mut tick: StreamTick) {
        if tick.quote.previous_day_price.is_none()
            && let Some(old) = self.latest.get(&key)
        {
            tick.quote.previous_day_price = old.quote.previous_day_price;
        }
        self.latest.insert(key, tick);
    }

    fn drain(&mut self) -> Vec<StreamTick> {
        self.latest.drain().map(|(_, tick)| tick).collect()
    }
}

fn run(
    engine: &Mutex<Engine>,
    book: &WatchlistQuoteBook,
    provider: &dyn QuoteProvider,
    repaint: &Arc<dyn Fn() + Send + Sync>,
    shutdown: &AtomicBool,
) {
    let inbox = Arc::new(Mutex::new(TickInbox::default()));
    let mut sockets: HashMap<DataSource, QuoteSocket> = HashMap::new();
    let streamed: Vec<(DataSource, &dyn QuoteStream)> = venues()
        .filter_map(|venue| Some((venue.info().id, venue.quote_stream()?)))
        .collect();
    let mut last_round = i64::MIN / 2;
    let mut seen_revision = book.revision();

    while !shutdown.load(Ordering::Acquire) {
        std::thread::sleep(TICK);
        let now = now_ms();
        let (streams, interval, active, renew) = {
            let mut guard = lock(engine);
            guard.expire_leases(now);
            (
                streamed
                    .iter()
                    .map(|&(source, stream)| (source, stream, guard.stream_products(source)))
                    .collect::<Vec<_>>(),
                guard.poll_interval_ms(),
                guard.has_subscriptions(),
                guard.lease_aging(now),
            )
        };
        if renew {
            // A sidebar that is on screen answers by drawing; one that is not lapses.
            repaint();
        }

        // One socket per streamed source, for every product any visible sidebar shows of it.
        for (source, stream, products) in streams {
            if sockets.get(&source).map(QuoteSocket::products) == Some(products.as_slice()) {
                continue;
            }
            sockets.remove(&source);
            if !products.is_empty() {
                let target = Arc::clone(&inbox);
                let subscribed = products.clone();
                if let Some(socket) = QuoteSocket::connect(stream, products, move |tick| {
                    let key = VenueSymbol::new(tick.source, &tick.product_id);
                    if tick.source == source
                        && subscribed
                            .binary_search_by(|p| p.as_str().cmp(key.as_str()))
                            .is_ok()
                    {
                        lock(&target).push(key, tick);
                    }
                    true
                }) {
                    sockets.insert(source, socket);
                }
            }
        }

        let ticks = lock(&inbox).drain();
        if !ticks.is_empty() {
            lock(engine).receive_ticks(ticks, now);
        }

        if active && now - last_round >= interval {
            last_round = now;
            engine::poll(engine, provider, &now_ms);
        }

        let revision = book.revision();
        if revision != seen_revision {
            seen_revision = revision;
            repaint();
        }
    }
}
