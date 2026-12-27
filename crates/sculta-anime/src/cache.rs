//! Keeps what was made before. Most changes to a character leave most of it as it was, and someone
//! who draws hair or paints a sleeve should not wait for the head to be made again.

use std::any::Any;
use std::cell::RefCell;

/// Pieces kept at once, the latest used last.
const MOST: usize = 24;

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
        if k.len() >= MOST {
            k.remove(0);
        }
        k.push((key, Box::new(out.clone())));
    });
    out
}

#[cfg(test)]
mod tests {
    use super::made_once;

    #[test]
    fn a_piece_is_made_once_for_each_key() {
        let mut made = 0;
        let mut ask = |key: &str, n: u32| made_once(key.to_string(), || { made += 1; n });
        assert_eq!((ask("a", 1), ask("a", 2), ask("b", 3), ask("a", 4)), (1, 1, 3, 1));
        for i in 0..40 {
            ask(&format!("k{i}"), i);
        }
        assert_eq!(ask("a", 5), 5, "the oldest make room");
        assert_eq!(made, 43);
    }
}
