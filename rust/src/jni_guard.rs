//! Panics at the JNI boundary.
//!
//! A panic that reaches the end of an `extern "system"` function aborts the
//! process. The node, every attached app's pipe and the VPN go with it, and
//! the tombstone shows only `SIGABRT`. So every JNI export runs its body
//! through [`catch`], which turns a panic into that export's own failure
//! value. [`log_panics`] sends each panic's message and place to logcat:
//! the default hook writes to stderr, which Android throws away.

use std::panic::{catch_unwind, AssertUnwindSafe};

/// Run the body of the JNI export `call`. `None` if it panicked.
///
/// Unwind safety is asserted, not proven. What a panic can leave half changed
/// sits behind mutexes. Most locks here take a poisoned mutex's value as it
/// is; one taken with a plain `unwrap()` panics again on its next use, and
/// that call is caught here too.
pub(crate) fn catch<T>(call: &'static str, body: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(value) => Some(value),
        Err(_) => {
            tracing::error!(call, "JNI call panicked; it returns its failure value");
            None
        }
    }
}

/// Log every panic, on any thread, before it unwinds, then run the hook that
/// was there before. Panics in the node's own tasks and threads are logged
/// too: tokio catches those, and nothing reported them. Installed once.
pub(crate) fn log_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let thread = thread.name().unwrap_or("unnamed");
            tracing::error!(thread, "panic: {info}");
            previous(info);
        }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_that_returns_is_passed_through() {
        assert_eq!(catch("test", || 7), Some(7));
    }

    #[test]
    fn a_panic_becomes_none_instead_of_unwinding() {
        let caught = catch("test", || -> i32 { panic!("deliberate") });
        assert_eq!(caught, None);
    }

    #[test]
    fn an_early_return_in_the_body_is_its_value() {
        let body = |fail: bool| {
            catch("test", || {
                if fail {
                    return -1;
                }
                1
            })
        };
        assert_eq!(body(true), Some(-1));
        assert_eq!(body(false), Some(1));
    }
}
