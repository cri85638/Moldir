//! Keeps what was made before. Most changes to a character leave most of it as it was, and someone
//! who draws hair or paints a sleeve should not wait for the head to be made again.

use std::any::Any;
use std::cell::RefCell;

/// Pieces kept at once, the latest used last.
const MOST: usize = 40;
/// Kinds of pieces that take much room, and how many of each are kept.
const FEW: [(&str, usize); 4] = [("layers", 4), ("canvas", 6), ("spread", 6), ("tone", 12)];

thread_local! {
    static KEPT: RefCell<Vec<(String, Box<dyn Any>)>> = const { RefCell::new(Vec::new()) };
}

/// What `f` makes, or what it made before under the same key. The key must hold everything the
/// result depends on.
pub fn made_once<T: Clone + 'static>(key: String, f: impl FnOnce() -> T) -> T {
    let known = KEPT.with(|k| {
        let mut k = k.borrow_mut();
        let i = k.iter().position(|e| e.0 == key && e.1.is::<T>())?;
        let e = k.remove(i);
        let out = e.1.downcast_ref::<T>().cloned();
        k.push(e);
        out
    });
    if let Some(out) = known {
        return out;
    }
    let out = f();
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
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
        k.push((key, Box::new(out.clone())));
    });
    out
}

/// Drops the pieces whose key begins like this.
pub fn forget(start: &str) {
    KEPT.with(|k| k.borrow_mut().retain(|e| !e.0.starts_with(start)));
}

#[cfg(test)]
mod tests {
    use super::made_once;

    #[test]
    fn a_piece_is_made_once_for_each_key() {
        let mut made = 0;
        let mut ask = |key: &str, n: u32| made_once(key.to_string(), || { made += 1; n });
        assert_eq!((ask("a", 1), ask("a", 2), ask("b", 3), ask("a", 4)), (1, 1, 3, 1));
        for i in 0..60 {
            ask(&format!("k{i}"), i);
        }
        assert_eq!(ask("a", 5), 5, "the oldest make room");
        assert_eq!(made, 63);
        // Of what is large only the last few stay.
        for i in 0..5 {
            made_once(format!("layers {i}"), || i);
        }
        assert_eq!((made_once("layers 4".into(), || 9), made_once("layers 0".into(), || 9)), (4, 9));
    }
}
