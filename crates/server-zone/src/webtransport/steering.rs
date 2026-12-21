//! Steering has its own serial space. Loss cannot advance a reliable command.
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct State {
    highest: Option<u32>,
    pending: Option<(u32, i8, i8)>,
    applied: u32,
    silent: Option<u8>,
    generation: u64,
}

#[derive(Default, Clone)]
pub(crate) struct Steering(Arc<Mutex<State>>);

impl Steering {
    pub fn submit(&self, seq: u32, x: i8, z: i8, generation: u64) -> bool {
        if let Ok(mut state) = self.0.lock()
            && generation == state.generation
            && state.highest.is_none_or(|n| crate::delta::newer(seq, n))
        {
            state.highest = Some(seq);
            state.pending = Some((seq, x, z));
            return true;
        }
        false
    }

    pub fn advance(&self) -> Option<(i8, i8)> {
        let mut state = self.0.lock().ok()?;
        if let Some((seq, x, z)) = state.pending.take() {
            state.applied = seq;
            state.silent = ((x, z) != (0, 0)).then_some(0);
            return Some((x, z));
        }
        let count = state.silent.as_mut()?;
        *count += 1;
        if *count == 3 {
            state.silent = None;
            return Some((0, 0));
        }
        None
    }

    pub fn sample(&self) -> (u32, u64) {
        self.0.lock().map_or((0, 0), |s| (s.applied, s.generation))
    }

    pub fn invalidate(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.pending = None;
            s.silent = None;
            s.generation = s.generation.wrapping_add(1);
        }
    }
}

#[test]
fn reordered_datagrams_do_not_cancel_routes_or_run_forever() {
    let input = Steering::default();
    input.submit(u32::MAX, 0, 1, 0);
    input.submit(0, 1, 0, 0);
    input.submit(u32::MAX, 0, 1, 0);
    assert_eq!(input.advance(), Some((1, 0)));
    assert_eq!(input.advance(), None);
    assert_eq!(input.advance(), None);
    assert_eq!(input.advance(), Some((0, 0)));
    assert_eq!(input.advance(), None);
    input.submit(1, 1, 1, 0);
    input.invalidate();
    input.submit(2, 1, 1, 0);
    assert_eq!(input.advance(), None);
    input.submit(3, 1, 1, 1);
    assert_eq!(input.advance(), Some((1, 1)));
    assert_eq!(input.sample(), (3, 1));
}
