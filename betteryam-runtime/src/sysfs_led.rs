use crate::device::LedBackend;
use anyhow::{bail, Context, Result};
use std::{fs, path::Path};

/// Writes each frame channel to its own LED class `brightness` node.
pub struct SysfsLeds {
    label: &'static str,
    channels: &'static [&'static str],
}

impl SysfsLeds {
    /// `channels` lists the `brightness` nodes in frame channel order.
    pub fn open(label: &'static str, channels: &'static [&'static str]) -> Result<Self> {
        if channels.is_empty() {
            bail!("{label} LED backend has no channels");
        }
        if let Some(path) = channels.iter().find(|path| !Path::new(path).exists()) {
            bail!("{label} LED sysfs node is missing: {path}");
        }
        Ok(Self { label, channels })
    }
}

impl LedBackend for SysfsLeds {
    fn show(&self, frame: &[u8]) -> Result<()> {
        if frame.len() != self.channels.len() {
            bail!("unexpected {} LED frame length", self.label);
        }
        for (path, value) in self.channels.iter().zip(frame) {
            fs::write(path, value.to_string())
                .with_context(|| format!("write {} LED node {path}", self.label))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_nodes() {
        const CHANNELS: &[&str] = &["/nonexistent/betteryam/led/brightness"];
        let error = SysfsLeds::open("Test", CHANNELS).err().unwrap();
        assert!(error.to_string().contains("missing"));
    }

    #[test]
    fn writes_frame_values_in_channel_order() {
        let dir = std::env::temp_dir().join(format!("betteryam-sysfs-led-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let paths: Vec<&'static str> = (0..3)
            .map(|i| {
                let path = dir.join(format!("led{i}"));
                fs::write(&path, "0").unwrap();
                &*Box::leak(path.to_string_lossy().into_owned().into_boxed_str())
            })
            .collect();
        let channels: &'static [&'static str] = Box::leak(paths.into_boxed_slice());
        let leds = SysfsLeds::open("Test", channels).unwrap();
        leds.show(&[1, 2, 255]).unwrap();
        let written: Vec<_> = channels
            .iter()
            .map(|path| fs::read_to_string(path).unwrap())
            .collect();
        assert_eq!(written, ["1", "2", "255"]);
        assert!(leds.show(&[1, 2]).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
