//! "Open folders in Arke": what the system's file manager would have shown, handed to Arke
//! (Windows: `windows/takeover.rs` and the app's folder handler).

use arke_core::takeover::Target;

/// A folder to show in Arke.
pub struct OpenRequest {
    /// The folder, the Recycle Bin or Home.
    pub target: Target,
    /// File names to select (items directly in the folder).
    pub select: Vec<String>,
    /// Thread of the Explorer window being replaced; it owns the foreground until it goes.
    pub explorer_thread: u32,
    /// From the early path (#285): File Explorer's launcher was ended, no window to replace. The
    /// tab it opens is marked, and a File Explorer window on the same target that comes anyway
    /// (the launcher had handed it over already) shows in that tab while it still shows it.
    pub early: bool,
    /// From the early path, on the network: nobody looked whether the folder is there. Arke checks
    /// it off the UI thread first, answers `false` when it is not a folder it can list (File
    /// Explorer then gets it back), and opens nothing once `reply` is no longer awaited (no answer
    /// in time: File Explorer has it already).
    pub unchecked: bool,
    /// Answered `true` when Arke can show the request, including the completed folder listing
    /// and selection when an existing Explorer window is being replaced.
    pub reply: flume::Sender<bool>,
}

/// An accepted Win+E press. If delivery is abandoned, give it back to the system.
pub struct WinERequest(Option<fn()>);

impl WinERequest {
    #[cfg(windows)]
    pub(crate) fn new(fallback: fn()) -> Self {
        Self(Some(fallback))
    }

    /// The key remains with the system, or Arke already opened a window for it.
    pub fn delivered(mut self) {
        self.0 = None;
    }
}

impl Drop for WinERequest {
    fn drop(&mut self) {
        if let Some(fallback) = self.0.take() {
            fallback();
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::WinERequest;

    #[test]
    fn win_e_falls_back_only_for_cancelled_deliveries() {
        static FALLBACKS: AtomicU32 = AtomicU32::new(0);
        fn fallback() {
            FALLBACKS.fetch_add(1, Ordering::Relaxed);
        }

        WinERequest::new(fallback).delivered();
        assert_eq!(FALLBACKS.load(Ordering::Relaxed), 0);
        drop(WinERequest::new(fallback));
        assert_eq!(FALLBACKS.load(Ordering::Relaxed), 1);
    }
}
