//! The clock and thread functions that `std` does not provide in a browser.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use std::{thread, time::Instant};

#[cfg(target_arch = "wasm32")]
pub(crate) use web_time::Instant;

#[cfg(target_arch = "wasm32")]
pub(crate) mod thread {
    pub(crate) use std::thread::{Builder, JoinHandle, panicking};
    use std::time::Duration;

    use wasm_bindgen::prelude::*;

    use super::Instant;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = setTimeout)]
        fn set_timeout(callback: &js_sys::Function, millis: f64);
    }

    /// Browsers round nested timers up to 4 ms, so shorter waits spin.
    const SHORTEST_TIMER: Duration = Duration::from_millis(4);

    /// Suspends the wasm stack with JSPI, which leaves the event loop running.
    #[expect(deprecated, reason = "JSPI is experimental in wasm-bindgen")]
    pub(crate) fn sleep(duration: Duration) {
        if duration < SHORTEST_TIMER {
            let start = Instant::now();
            while start.elapsed() < duration {}
            return;
        }
        let timer = js_sys::Promise::new(&mut |resolve, _| {
            set_timeout(resolve.unchecked_ref(), duration.as_secs_f64() * 1000.0);
        });
        js_sys::futures::jspi_block_on_promise(&timer).expect("a timer never rejects");
    }
}
