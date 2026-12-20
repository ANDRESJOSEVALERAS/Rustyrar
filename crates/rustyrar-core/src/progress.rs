use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::RustyRarError;

/// Cooperative cancellation token shared across rayon worker threads and Tauri commands.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn check(&self) -> Result<(), RustyRarError> {
        if self.is_cancelled() {
            Err(RustyRarError::Cancelled)
        } else {
            Ok(())
        }
    }
}

/// Live progress snapshot emitted to CLI or Desktop UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub operation: String,
    pub current_file: String,
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub elapsed_ms: u64,
    pub speed_mb_s: f64,
    pub percent: f64,
}

/// Thread-safe progress tracker with throttled callback emission.
pub struct ProgressTracker {
    operation: String,
    started: Instant,
    files_done: AtomicU64,
    files_total: AtomicU64,
    bytes_done: AtomicU64,
    bytes_total: AtomicU64,
    last_emit_ms: AtomicU64,
    current_file: std::sync::Mutex<String>,
    callback: Arc<dyn Fn(ProgressEvent) + Send + Sync>,
}

impl ProgressTracker {
    pub fn new(
        operation: impl Into<String>,
        files_total: u64,
        bytes_total: u64,
        callback: impl Fn(ProgressEvent) + Send + Sync + 'static,
    ) -> Self {
        Self {
            operation: operation.into(),
            started: Instant::now(),
            files_done: AtomicU64::new(0),
            files_total: AtomicU64::new(files_total),
            bytes_done: AtomicU64::new(0),
            bytes_total: AtomicU64::new(bytes_total),
            last_emit_ms: AtomicU64::new(0),
            current_file: std::sync::Mutex::new(String::new()),
            callback: Arc::new(callback),
        }
    }

    pub fn noop(operation: impl Into<String>) -> Self {
        Self::new(operation, 0, 0, |_| {})
    }

    pub fn set_totals(&self, files_total: u64, bytes_total: u64) {
        self.files_total.store(files_total, Ordering::Relaxed);
        self.bytes_total.store(bytes_total, Ordering::Relaxed);
    }

    pub fn set_current_file(&self, name: impl Into<String>) {
        if let Ok(mut guard) = self.current_file.lock() {
            *guard = name.into();
        }
        self.maybe_emit(false);
    }

    pub fn inc_files(&self, delta: u64) {
        self.files_done.fetch_add(delta, Ordering::Relaxed);
        self.maybe_emit(false);
    }

    pub fn inc_bytes(&self, delta: u64) {
        self.bytes_done.fetch_add(delta, Ordering::Relaxed);
        self.maybe_emit(false);
    }

    pub fn finish(&self) {
        self.maybe_emit(true);
    }

    pub fn snapshot(&self) -> ProgressEvent {
        let elapsed = self.started.elapsed();
        let elapsed_ms = elapsed.as_millis() as u64;
        let bytes_done = self.bytes_done.load(Ordering::Relaxed);
        let bytes_total = self.bytes_total.load(Ordering::Relaxed);
        let files_done = self.files_done.load(Ordering::Relaxed);
        let files_total = self.files_total.load(Ordering::Relaxed);
        let secs = elapsed.as_secs_f64();
        let speed_mb_s = if secs > 0.001 {
            (bytes_done as f64 / (1024.0 * 1024.0)) / secs
        } else {
            0.0
        };
        let percent = if bytes_total > 0 {
            ((bytes_done as f64 / bytes_total as f64) * 100.0).min(100.0)
        } else if files_total > 0 {
            ((files_done as f64 / files_total as f64) * 100.0).min(100.0)
        } else {
            0.0
        };
        let current_file = self
            .current_file
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();

        ProgressEvent {
            operation: self.operation.clone(),
            current_file,
            files_done,
            files_total,
            bytes_done,
            bytes_total,
            elapsed_ms,
            speed_mb_s,
            percent,
        }
    }

    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    fn maybe_emit(&self, force: bool) {
        let now_ms = self.started.elapsed().as_millis() as u64;
        if !force {
            let prev = self.last_emit_ms.load(Ordering::Relaxed);
            if now_ms.saturating_sub(prev) < 60 {
                return;
            }
            if self
                .last_emit_ms
                .compare_exchange(prev, now_ms, Ordering::Relaxed, Ordering::Relaxed)
                .is_err()
            {
                return;
            }
        }
        (self.callback)(self.snapshot());
    }
}

/// Reader wrapper that tracks processed bytes and aborts promptly on cancellation.
pub struct TrackedReader<'a, R> {
    inner: R,
    tracker: &'a ProgressTracker,
    cancel: &'a CancelToken,
}

impl<'a, R> TrackedReader<'a, R> {
    pub fn new(inner: R, tracker: &'a ProgressTracker, cancel: &'a CancelToken) -> Self {
        Self {
            inner,
            tracker,
            cancel,
        }
    }
}

impl<R: Read> Read for TrackedReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.cancel.is_cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "operation cancelled"));
        }
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.tracker.inc_bytes(n as u64);
        }
        Ok(n)
    }
}

/// Writer wrapper that tracks processed bytes and aborts promptly on cancellation.
pub struct TrackedWriter<'a, W> {
    inner: W,
    tracker: &'a ProgressTracker,
    cancel: &'a CancelToken,
}

impl<'a, W> TrackedWriter<'a, W> {
    pub fn new(inner: W, tracker: &'a ProgressTracker, cancel: &'a CancelToken) -> Self {
        Self {
            inner,
            tracker,
            cancel,
        }
    }

    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> Write for TrackedWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.cancel.is_cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "operation cancelled"));
        }
        let n = self.inner.write(buf)?;
        if n > 0 {
            self.tracker.inc_bytes(n as u64);
        }
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
