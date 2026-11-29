use anyhow::Result;
use betteryam_runtime::{
    device::{AdapterProfile, ColorOrder, DeviceAdapter, LedBackend},
    sysfs_led::SysfsLeds,
};

const LED_COUNT: usize = 6;
const CHANNEL_COUNT: usize = LED_COUNT * 3;

const LED_PATHS: [&str; CHANNEL_COUNT] = [
    "/sys/class/leds/mini2:red:ring1/brightness",
    "/sys/class/leds/mini2:green:ring1/brightness",
    "/sys/class/leds/mini2:blue:ring1/brightness",
    "/sys/class/leds/mini2:red:ring2/brightness",
    "/sys/class/leds/mini2:green:ring2/brightness",
    "/sys/class/leds/mini2:blue:ring2/brightness",
    "/sys/class/leds/mini2:red:ring3/brightness",
    "/sys/class/leds/mini2:green:ring3/brightness",
    "/sys/class/leds/mini2:blue:ring3/brightness",
    "/sys/class/leds/mini2:red:ring4/brightness",
    "/sys/class/leds/mini2:green:ring4/brightness",
    "/sys/class/leds/mini2:blue:ring4/brightness",
    "/sys/class/leds/mini2:red:ring5/brightness",
    "/sys/class/leds/mini2:green:ring5/brightness",
    "/sys/class/leds/mini2:blue:ring5/brightness",
    "/sys/class/leds/mini2:red:ring6/brightness",
    "/sys/class/leds/mini2:green:ring6/brightness",
    "/sys/class/leds/mini2:blue:ring6/brightness",
];

pub struct YandexMini2;

impl DeviceAdapter for YandexMini2 {
    fn profile(&self) -> AdapterProfile {
        AdapterProfile {
            id: "yandexmini2".into(),
            model: String::new(),
            led_count: LED_COUNT,
            color_order: ColorOrder::Rgb,
            sensors_proximity: false,
            sensors_ambient_light: false,
        }
    }

    fn create_led_backend(&self) -> Result<Box<dyn LedBackend>> {
        Ok(Box::new(SysfsLeds::open("Yandex Mini 2", &LED_PATHS)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_describes_mini2_hardware() {
        let profile = YandexMini2.profile();
        assert_eq!(profile.id, "yandexmini2");
        assert_eq!(profile.led_count, LED_COUNT);
        assert!(matches!(profile.color_order, ColorOrder::Rgb));
        assert!(!profile.sensors_proximity);
        assert!(!profile.sensors_ambient_light);
        assert!(YandexMini2.create_clock_backend().is_none());
    }

    #[test]
    fn led_paths_cover_every_ring_channel_in_rgb_order() {
        for (index, path) in LED_PATHS.iter().enumerate() {
            let color = ["red", "green", "blue"][index % 3];
            let element = index / 3 + 1;
            assert_eq!(
                *path,
                format!("/sys/class/leds/mini2:{color}:ring{element}/brightness")
            );
        }
    }
}
