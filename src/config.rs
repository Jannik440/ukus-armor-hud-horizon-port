use std::{fmt::Write as _, io};

macro_rules! options {
    ($name:ident { $($variant:ident => $key:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            pub const fn key(self) -> &'static str {
                match self { $(Self::$variant => $key),+ }
            }
            pub fn cycle(self, backwards: bool) -> Self {
                let pos = Self::ALL.iter().position(|entry| *entry == self).unwrap();
                let len = Self::ALL.len();
                Self::ALL[(pos + if backwards { len - 1 } else { 1 }) % len]
            }
        }
        impl Value for $name {
            fn read(raw: &str) -> Option<Self> {
                let key = raw.strip_prefix('"')?.strip_suffix('"')?;
                Self::ALL.iter().copied().find(|entry| entry.key() == key)
            }
            fn write(self, output: &mut String) {
                let _ = write!(output, "\"{}\"", self.key());
            }
        }
    };
}

options!(Anchor {
    TopCenter => "TOP_CENTER", Top => "TOP", VertCenter => "VERT_CENTER",
    Bottom => "BOTTOM", Hotbar => "HOTBAR",
});
options!(Side { Left => "LEFT", Right => "RIGHT" });
options!(Style { Hotbar => "HOTBAR", RoundedCorners => "ROUNDED_CORNERS", Rounded => "ROUNDED", None => "NONE" });
options!(Orientation { Horizontal => "HORIZONTAL", Vertical => "VERTICAL" });
options!(WidgetShown { Always => "ALWAYS", IfAnyPresent => "IF_ANY_PRESENT", NotEmpty => "NOT_EMPTY", DamagedPieces => "DAMAGED_PIECES" });
options!(OffhandSlotBehavior { AlwaysIgnore => "ALWAYS_IGNORE", Adhere => "ADHERE", AlwaysLeaveSpace => "ALWAYS_LEAVE_SPACE" });
options!(DurabilityDisplay { Bar => "BAR", Numeric => "NUMERIC", Percentage => "PERCENTAGE" });

impl Anchor {
    pub const fn is_top(self) -> bool {
        matches!(self, Self::Top | Self::TopCenter)
    }
}
impl Side {
    pub const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

trait Value: Copy {
    fn read(raw: &str) -> Option<Self>;
    fn write(self, output: &mut String);
}
macro_rules! scalar {
    ($($t:ty),+) => { $(
        impl Value for $t {
            fn read(raw: &str) -> Option<Self> { raw.parse().ok() }
            fn write(self, output: &mut String) { let _ = write!(output, "{self}"); }
        }
    )+ };
}
scalar!(i32, bool, f64);

macro_rules! config_fields {
    ($($field:ident: $type:ty = $default:expr, $key:literal;)+) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Config { $(pub $field: $type),+ }
        impl Default for Config {
            fn default() -> Self { Self { $($field: $default),+ } }
        }
        impl Config {
            fn assign(&mut self, key: &str, value: &str) -> bool {
                match key {
                    $($key => <$type>::read(value).map(|parsed| self.$field = parsed).is_some(),)+
                    _ => true,
                }
            }
            pub fn to_toml(&self) -> String {
                let mut result = String::new();
                $(
                    result.push_str(concat!($key, " = "));
                    self.$field.write(&mut result);
                    result.push('\n');
                )+
                result
            }
        }
    };
}

config_fields! {
    enabled: bool = true, "enabled";
    anchor: Anchor = Anchor::Hotbar, "anchor";
    side: Side = Side::Left, "side";
    offset_x: i32 = 0, "offsetX";
    offset_y: i32 = 0, "offsetY";
    style: Style = Style::Hotbar, "style";
    orientation: Orientation = Orientation::Horizontal, "orientation";
    widget_shown: WidgetShown = WidgetShown::NotEmpty, "widgetShown";
    offhand_slot_behavior: OffhandSlotBehavior = OffhandSlotBehavior::Adhere, "offhandSlotBehavior";
    durability_display: DurabilityDisplay = DurabilityDisplay::Bar, "durabilityDisplay";
    offhand_durability: bool = true, "offHandDurability";
    mainhand_durability: bool = false, "mainHandDurability";
    push_bossbars: bool = true, "pushBossbars";
    push_status_effect_icons: bool = true, "pushStatusEffectIcons";
    push_subtitles: bool = true, "pushSubtitles";
    reversed: bool = false, "reversed";
    icons_shown: bool = true, "iconsShown";
    warning_shown: bool = true, "warningShown";
    play_break_sound: bool = true, "playBreakSound";
    min_durability_value: i32 = 20, "minDurabilityValue";
    min_durability_percentage: f64 = 0.1, "minDurabilityPercentage";
    warning_bob_intensity: i32 = 3, "warningBobIntensity";
}

impl Config {
    pub fn from_toml(input: &str) -> io::Result<Self> {
        let mut config = Self::default();
        for line in input.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected key = value",
                ));
            };
            if !config.assign(key.trim(), value.trim()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid {key}"),
                ));
            }
        }
        if !config.min_durability_percentage.is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid percentage",
            ));
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fabric_defaults_and_round_trip() {
        let input = include_str!("../tests/fixtures/fabric-default.toml");
        let defaults = Config::from_toml(input).unwrap();
        assert_eq!(defaults, Config::default());
        assert_eq!(defaults.to_toml(), input);
        let changed = Config {
            style: Style::Rounded,
            anchor: Anchor::TopCenter,
            offhand_durability: false,
            offset_x: -18,
            min_durability_percentage: 0.33,
            ..defaults
        };
        assert_eq!(Config::from_toml(&changed.to_toml()).unwrap(), changed);
    }

    #[test]
    fn invalid_input_does_not_replace_config() {
        assert!(Config::from_toml("warningShown = yes").is_err());
        assert!(Config::from_toml("minDurabilityPercentage = NaN").is_err());
        assert!(Config::from_toml("style = \"OTHER\"").is_err());
        assert_eq!(
            Config::from_toml("enabled = false # saved").unwrap().anchor,
            Anchor::Hotbar
        );
    }

    #[test]
    fn cycles_wrap_in_both_directions() {
        assert_eq!(Style::Hotbar.cycle(true), Style::None);
        assert_eq!(Style::None.cycle(false), Style::Hotbar);
    }
}
