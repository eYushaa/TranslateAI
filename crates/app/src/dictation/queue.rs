//! Tek işçili iş kuyruğu: canlı taslaklarda yalnızca en yeni iş, tamamlanan cümlelerde ise hepsi sırayla işlenir.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

struct State<J> {
    live: Option<J>,
    ordered: VecDeque<J>,
    live_running: bool,
    closed: bool,
}

pub struct Queue<J> {
    state: Mutex<State<J>>,
    wake: Condvar,
}

impl<J> Queue<J> {
    pub fn new() -> Self {
        Queue { state: Mutex::new(State { live: None, ordered: VecDeque::new(), live_running: false, closed: false }), wake: Condvar::new() }
    }

    fn lock(&self) -> MutexGuard<'_, State<J>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Bekleyen eski taslağın yerine geçer.
    pub fn push_live(&self, job: J) {
        self.lock().live = Some(job);
        self.wake.notify_one();
    }

    /// `true` dönerse şu an bir taslak işleniyordur; çağıran onu kesebilir.
    pub fn push_ordered(&self, job: J) -> bool {
        let mut s = self.lock();
        s.live = None;
        s.ordered.push_back(job);
        self.wake.notify_one();
        s.live_running
    }

    pub fn close(&self) {
        self.lock().closed = true;
        self.wake.notify_all();
    }

    pub fn next(&self) -> Option<J> {
        let mut s = self.lock();
        s.live_running = false;
        loop {
            if s.closed {
                return None;
            }
            if let Some(j) = s.ordered.pop_front() {
                return Some(j);
            }
            if let Some(j) = s.live.take() {
                s.live_running = true;
                return Some(j);
            }
            s = self.wake.wait(s).unwrap_or_else(|e| e.into_inner());
        }
    }
}
