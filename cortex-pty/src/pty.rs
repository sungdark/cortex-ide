use anyhow::Result;
use portable_pty::{CommandBuilder, PtyPair, PtySize as NativePtySize, native_pty_system};
use std::io::{Read, Write};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PtyError {
    #[error("Failed to create PTY: {0}")]
    CreationFailed(String),
    #[error("Failed to spawn shell: {0}")]
    SpawnFailed(String),
    #[error("PTY not running")]
    NotRunning,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy)]
pub struct PtySize {
    pub rows: u16,
    pub cols: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
}

impl Default for PtySize {
    fn default() -> Self {
        Self {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

impl PtySize {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            rows,
            cols,
            pixel_width: cols * 8,
            pixel_height: rows * 16,
        }
    }

    pub fn with_pixels(rows: u16, cols: u16, pixel_width: u16, pixel_height: u16) -> Self {
        Self {
            rows,
            cols,
            pixel_width,
            pixel_height,
        }
    }
}

impl From<PtySize> for NativePtySize {
    fn from(size: PtySize) -> Self {
        NativePtySize {
            rows: size.rows,
            cols: size.cols,
            pixel_width: size.pixel_width,
            pixel_height: size.pixel_height,
        }
    }
}

pub struct PtySession {
    pty_pair: PtyPair,
    reader: Box<dyn Read + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send>,
    size: PtySize,
}

impl PtySession {
    pub fn spawn(shell: &str, size: PtySize) -> Result<Self, PtyError> {
        let pty_system = native_pty_system();

        let pair = pty_system
            .openpty(size.into())
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        let mut cmd = CommandBuilder::new(shell);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| PtyError::SpawnFailed(e.to_string()))?;

        let reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        let writer = pair
            .master
            .take_writer()
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        Ok(Self {
            pty_pair: pair,
            reader,
            writer,
            child,
            size,
        })
    }

    pub fn spawn_in_dir(shell: &str, working_dir: &str, size: PtySize) -> Result<Self, PtyError> {
        let pty_system = native_pty_system();

        let pair = pty_system
            .openpty(size.into())
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        let mut cmd = CommandBuilder::new(shell);
        cmd.cwd(working_dir);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| PtyError::SpawnFailed(e.to_string()))?;

        let reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        let writer = pair
            .master
            .take_writer()
            .map_err(|e| PtyError::CreationFailed(e.to_string()))?;

        Ok(Self {
            pty_pair: pair,
            reader,
            writer,
            child,
            size,
        })
    }

    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, PtyError> {
        self.reader.read(buf).map_err(PtyError::Io)
    }

    pub fn write(&mut self, data: &[u8]) -> Result<usize, PtyError> {
        self.writer.write(data).map_err(PtyError::Io)
    }

    pub fn write_str(&mut self, s: &str) -> Result<usize, PtyError> {
        self.write(s.as_bytes())
    }

    pub fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        self.size = size;
        self.pty_pair
            .master
            .resize(size.into())
            .map_err(|e| PtyError::CreationFailed(e.to_string()))
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn wait(&mut self) -> Result<i32, PtyError> {
        self.child
            .wait()
            .map(|_| 0i32)
            .map_err(|e| PtyError::SpawnFailed(e.to_string()))
    }

    pub fn kill(&mut self) -> Result<(), PtyError> {
        self.child
            .kill()
            .map_err(|e| PtyError::SpawnFailed(e.to_string()))
    }

    pub fn size(&self) -> PtySize {
        self.size
    }

    pub fn flush(&mut self) -> Result<(), PtyError> {
        self.writer.flush().map_err(PtyError::Io)
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        let _ = self.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pty_size_default() {
        let size = PtySize::default();
        assert_eq!(size.rows, 24);
        assert_eq!(size.cols, 80);
    }

    #[test]
    fn test_pty_size_new() {
        let size = PtySize::new(40, 120);
        assert_eq!(size.rows, 40);
        assert_eq!(size.cols, 120);
        assert!(size.pixel_width > 0);
        assert!(size.pixel_height > 0);
    }

    #[test]
    fn test_pty_size_with_pixels() {
        let size = PtySize::with_pixels(30, 100, 800, 600);
        assert_eq!(size.rows, 30);
        assert_eq!(size.cols, 100);
        assert_eq!(size.pixel_width, 800);
        assert_eq!(size.pixel_height, 600);
    }

    #[test]
    fn test_pty_size_into_native() {
        let size = PtySize::new(25, 100);
        let native: NativePtySize = size.into();
        assert_eq!(native.rows, 25);
        assert_eq!(native.cols, 100);
    }
}
