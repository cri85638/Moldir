//! Keeps what was made before. Most changes to a character leave most of it as it was, and someone
//! who draws hair or paints a sleeve should not wait for the head to be made again.

use std::any::Any;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Pieces kept at once, the latest used last.
const MOST: usize = 40;
/// Kinds of pieces that take much room, and how many of each are kept.
const FEW: [(&str, usize); 4] = [("layers", 4), ("canvas", 6), ("spread", 6), ("tone", 12)];

type Kept = Vec<(String, Box<dyn Any + Send>)>;

/// One for all threads: what one of them has made another need not make again.
static KEPT: Mutex<Kept> = Mutex::new(Vec::new());

/// What is kept is whole at any moment, so a thread that failed does no harm to it.
pub fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What `f` makes, or what it made before under the same key. The key must hold everything the
/// result depends on.
pub fn made_once<T: Clone + Send + 'static>(key: String, f: impl FnOnce() -> T) -> T {
    once(&KEPT, key, f)
}

fn once<T: Clone + Send + 'static>(kept: &Mutex<Kept>, key: String, f: impl FnOnce() -> T) -> T {
    {
        let mut k = held(kept);
        if let Some(i) = k.iter().position(|e| e.0 == key && e.1.is::<T>()) {
            let e = k.remove(i);
            let out = e.1.downcast_ref::<T>().cloned();
            k.push(e);
            if let Some(out) = out { return out }
        }
    }
    let out = f();
    let new = Box::new(out.clone());
    let mut k = held(kept);
    // Another thread may have made the same in the meantime.
    k.retain(|e| e.0 != key);
    // Large pictures are kept by the few of a kind: the first word of the key says which.
    let kind = |key: &str| FEW.iter().position(|(n, _)| key.split(' ').next() == Some(*n));
    if let Some(n) = kind(&key) {
        while k.iter().filter(|e| kind(&e.0) == Some(n)).count() >= FEW[n].1 {
            let Some(i) = k.iter().position(|e| kind(&e.0) == Some(n)) else { break };
            k.remove(i);
        }
    }
    if k.len() >= MOST {
        k.remove(0);
    }
    k.push((key, new));
    out
}

/// Drops the pieces whose key begins like this.
pub fn forget(start: &str) {
    held(&KEPT).retain(|e| !e.0.starts_with(start));
}

/// Does two things at once where there are threads, one after the other in a browser.
pub fn both<A, B: Send>(here: impl FnOnce() -> A, beside: impl FnOnce() -> B + Send) -> (A, B) {
    if cfg!(target_arch = "wasm32") { return (here(), beside()) }
    let draft = crate::paint::draft();
    std::thread::scope(|s| {
        let b = s.spawn(move || crate::paint::drafting(draft, beside));
        let a = here();
        (a, b.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
    })
}

/// What `f` makes of each, on as many processors as there are.
pub fn each<T: Sync, R: Send>(of: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let many = if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get().min(8)).min(of.len()) };
    if many < 2 { return of.iter().map(f).collect() }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut out = Vec::new();
        while let Some((i, t)) = { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); of.get(i).map(|t| (i, t)) } { out.push((i, f(t))) }
        out
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..many).map(|_| s.spawn(work)).collect();
        let mut all = work();
        for h in hands { all.extend(h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))) }
        all
    });
    all.sort_unstable_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}

#[cfg(test)]
mod tests {
    use super::{once, Mutex};

    #[test]
    fn a_piece_is_made_once_for_each_key() {
        let kept = Mutex::new(Vec::new());
        let mut made = 0;
        let mut ask = |key: &str, n: u32| once(&kept, key.to_string(), || { made += 1; n });
        assert_eq!((ask("a", 1), ask("a", 2), ask("b", 3), ask("a", 4)), (1, 1, 3, 1));
        for i in 0..60 {
            ask(&format!("k{i}"), i);
        }
        assert_eq!(ask("a", 5), 5, "the oldest make room");
        assert_eq!(made, 63);
        // Of what is large only the last few stay.
        for i in 0..5 {
            once(&kept, format!("layers {i}"), || i);
        }
        assert_eq!((once(&kept, "layers 4".into(), || 9), once(&kept, "layers 0".into(), || 9)), (4, 9));
    }

    #[test]
    fn many_things_at_once_keep_their_order() {
        let of: Vec<u32> = (0..500).collect();
        assert_eq!(super::each(&of, |i| i * 3), of.iter().map(|i| i * 3).collect::<Vec<_>>());
        assert!(super::each(&[] as &[u32], |i| *i).is_empty());
    }

    #[test]
    fn two_things_at_once_give_what_they_gave_alone() {
        let (a, b) = super::both(|| crate::paint::draft(), || crate::paint::draft());
        assert_eq!((a, b), (false, false));
        assert_eq!(crate::paint::drafting(true, || super::both(crate::paint::draft, crate::paint::draft)), (true, true));
    }
}
