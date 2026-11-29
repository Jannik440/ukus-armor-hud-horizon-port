use crate::config::{
    Anchor, Config, DurabilityDisplay, OffhandSlotBehavior, Orientation, Side, Style, WidgetShown,
};

pub const SIZE: i32 = 22;
pub const STEP: i32 = 20;
const WARNING_SIZE: i32 = 8;
const FONT_HEIGHT: i32 = 9;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    pub item: u32,
    pub damage: i32,
    pub max_damage: i32,
}

impl Gear {
    pub fn present(self) -> bool {
        self.item != 0
    }

    pub fn damageable(self) -> bool {
        self.present() && self.max_damage > 0
    }

    pub fn warns(self, config: &Config) -> bool {
        self.damageable()
            && (1.0 - f64::from(self.damage) / f64::from(self.max_damage)
                <= config.min_durability_percentage
                || self.max_damage - self.damage <= config.min_durability_value)
    }

    pub fn durability_text(self, display: DurabilityDisplay) -> Option<String> {
        if !self.damageable() {
            return None;
        }
        match display {
            DurabilityDisplay::Bar => None,
            DurabilityDisplay::Numeric => Some((self.max_damage - self.damage).to_string()),
            DurabilityDisplay::Percentage if self.damage == 0 => Some(String::new()),
            DurabilityDisplay::Percentage => {
                let fraction = 1.0 - f64::from(self.damage) / f64::from(self.max_damage);
                Some(format!("{}%", (fraction * 100.0).floor() as i32))
            }
        }
    }

    pub fn bar_color(self) -> u32 {
        let remaining = (1.0 - self.damage as f32 / self.max_damage as f32).max(0.0);
        // Vanilla HSV: (remaining / 3, 1, 1) spans red, yellow and green.
        let hue = remaining.min(1.0) * 2.0;
        let (r, g) = if hue < 1.0 {
            (255, (255.0 * hue) as u32)
        } else {
            ((255.0 * (2.0 - hue)) as u32, 255)
        };
        0xff000000 | (r << 16) | (g << 8)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerHud {
    pub slots: [Gear; 6],
    pub main_arm: Side,
    pub selected: u8,
    pub attack_indicator_shown: bool,
}

pub struct Layout {
    pub rect: Rect,
    slots: [usize; 4],
    count: usize,
    pub vertical: bool,
    pub top: bool,
    pub extras_side: Side,
}

impl Layout {
    pub fn new(
        config: &Config,
        player: &PlayerHud,
        [width, height]: [i32; 2],
        safe_area: i32,
    ) -> Option<Self> {
        let armor = &player.slots[..4];
        let any = armor.iter().any(|gear| gear.present());
        let mut slots = [0; 4];
        let mut count = 0;
        let order = if config.reversed {
            [3, 2, 1, 0]
        } else {
            [0, 1, 2, 3]
        };
        for index in order {
            let shown = match config.widget_shown {
                WidgetShown::Always => true,
                WidgetShown::IfAnyPresent => any,
                WidgetShown::NotEmpty => armor[index].present(),
                WidgetShown::DamagedPieces => armor[index].warns(config),
            };
            if shown {
                slots[count] = index;
                count += 1;
            }
        }
        if count == 0 {
            return None;
        }

        let texture_width = SIZE + (count as i32 - 1) * STEP;
        let vertical = config.orientation == Orientation::Vertical;
        let (w, h) = if vertical {
            (SIZE, texture_width)
        } else {
            (texture_width, SIZE)
        };
        let top = config.anchor.is_top();
        let at_hotbar = config.anchor == Anchor::Hotbar;
        let flip = if at_hotbar {
            config.side == Side::Left
        } else {
            config.side == Side::Right
        };
        let extra_space = match config.offhand_slot_behavior {
            OffhandSlotBehavior::AlwaysIgnore => 0,
            OffhandSlotBehavior::AlwaysLeaveSpace if player.main_arm == config.side => 23,
            OffhandSlotBehavior::AlwaysLeaveSpace => 29,
            OffhandSlotBehavior::Adhere if player.main_arm == config.side => {
                if player.attack_indicator_shown { 23 } else { 0 }
            }
            OffhandSlotBehavior::Adhere if player.slots[5].present() => 29,
            OffhandSlotBehavior::Adhere => 0,
        };
        let x = match config.anchor {
            Anchor::TopCenter => (width - w) / 2,
            Anchor::Top | Anchor::VertCenter | Anchor::Bottom if flip => width - w,
            Anchor::Top | Anchor::VertCenter | Anchor::Bottom => 0,
            Anchor::Hotbar if flip => width / 2 - 98 - extra_space - w,
            Anchor::Hotbar => width / 2 + 98 + extra_space,
        }
        .saturating_add(if flip {
            config.offset_x.saturating_neg()
        } else {
            config.offset_x
        });
        let y = match config.anchor {
            Anchor::Bottom | Anchor::Hotbar => (height - h)
                .saturating_sub(config.offset_y)
                .saturating_sub(safe_area),
            Anchor::Top | Anchor::TopCenter => config.offset_y,
            Anchor::VertCenter => ((height - h) / 2).saturating_add(config.offset_y),
        };
        let extras_side = if at_hotbar {
            config.side
        } else {
            config.side.opposite()
        };
        Some(Self {
            rect: Rect { x, y, w, h },
            slots,
            count,
            vertical,
            top,
            extras_side,
        })
    }

    pub fn slots(&self) -> impl Iterator<Item = (usize, [i32; 2])> + '_ {
        self.slots[..self.count]
            .iter()
            .enumerate()
            .map(|(i, &slot)| {
                let step = i as i32 * STEP;
                let Rect { x, y, .. } = self.rect;
                let start = if self.vertical {
                    [x, y.saturating_add(step)]
                } else {
                    [x.saturating_add(step), y]
                };
                (slot, start)
            })
    }

    pub fn background(&self, style: Style, mut emit: impl FnMut(SpriteSlice)) {
        let width = SIZE + (self.count as i32 - 1) * STEP;
        let mut slice = |sprite, src_x, y, dest_x, w| {
            emit(SpriteSlice {
                sprite,
                src: Rect {
                    x: src_x,
                    y,
                    w,
                    h: SIZE,
                },
                x: dest_x,
            })
        };
        match style {
            Style::Hotbar => {
                slice(Sprite::Hotbar, 0, 0, 0, width - 3);
                slice(Sprite::Hotbar, 179, 0, width - 3, 3);
            }
            Style::RoundedCorners if self.count > 1 => {
                slice(Sprite::Offhand, 0, 1, 0, 3);
                slice(Sprite::Hotbar, 3, 0, 3, width - 6);
                slice(Sprite::Offhand, SIZE - 3, 1, width - 3, 3);
            }
            Style::Rounded if self.count > 1 => {
                slice(Sprite::Offhand, 0, 1, 0, SIZE - 1);
                for i in 1..self.count as i32 - 1 {
                    slice(Sprite::Offhand, 1, 1, 1 + i * STEP, STEP);
                }
                slice(Sprite::Offhand, 1, 1, width - STEP - 1, SIZE - 1);
            }
            Style::Rounded | Style::RoundedCorners => slice(Sprite::Offhand, 0, 1, 0, SIZE),
            Style::None => {}
        }
    }

    pub fn effective_rect(&self, config: &Config) -> Rect {
        let mut rect = self.rect;
        if !self.vertical {
            let warn = if config.warning_shown {
                WARNING_SIZE + 2 + config.warning_bob_intensity / 2
            } else {
                0
            };
            let text = if config.durability_display != DurabilityDisplay::Bar {
                FONT_HEIGHT
            } else {
                0
            };
            rect.h = rect.h.saturating_add(warn).saturating_add(text);
            if !self.top {
                rect.y = rect.y.saturating_sub(warn).saturating_sub(text);
            }
        }
        rect
    }

    pub fn pushes(&self, config: &Config) -> Pushes {
        let rect = self.effective_rect(config);
        let bottom = rect.y.saturating_add(rect.h);
        Pushes {
            boss: if config.push_bossbars && config.anchor == Anchor::TopCenter {
                bottom
            } else {
                0
            },
            effects: if config.push_status_effect_icons
                && config.anchor == Anchor::Top
                && config.side == Side::Right
            {
                bottom
            } else {
                0
            },
            subtitles: if config.push_subtitles
                && config.anchor == Anchor::Bottom
                && config.side == Side::Right
            {
                (rect.h - 25).max(0)
            } else {
                0
            },
        }
    }

    pub fn extras(&self, [mut x, mut y]: [i32; 2], text_width: Option<i32>, bob: i32) -> Extras {
        let text;
        if self.vertical {
            if self.extras_side == Side::Right {
                x = x.saturating_add(SIZE);
            }
            text = text_width.map(|width| {
                if self.extras_side == Side::Left {
                    x = x.saturating_sub(width + 2);
                }
                let pos = [
                    x.saturating_add(1),
                    y.saturating_add((SIZE - FONT_HEIGHT) / 2),
                ];
                if self.extras_side == Side::Right {
                    x = x.saturating_add(width + 2);
                }
                pos
            });
            if self.extras_side == Side::Left {
                x = x.saturating_sub(WARNING_SIZE + 2);
            }
            Extras {
                text,
                warning: [
                    x.saturating_add(1),
                    y.saturating_add(bob + (SIZE - WARNING_SIZE) / 2),
                ],
            }
        } else {
            if self.top {
                y = y.saturating_add(SIZE);
            }
            text = text_width.map(|width| {
                if !self.top {
                    y = y.saturating_sub(FONT_HEIGHT);
                }
                let pos = [x.saturating_add(SIZE / 2 - width / 2), y];
                if self.top {
                    y = y.saturating_add(FONT_HEIGHT);
                }
                pos
            });
            if !self.top {
                y = y.saturating_sub(WARNING_SIZE + 2);
            }
            Extras {
                text,
                warning: [
                    x.saturating_add((SIZE - WARNING_SIZE) / 2),
                    y.saturating_add(bob + 1),
                ],
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sprite {
    Hotbar,
    Offhand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteSlice {
    pub sprite: Sprite,
    pub src: Rect,
    pub x: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extras {
    pub text: Option<[i32; 2]>,
    pub warning: [i32; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pushes {
    pub boss: i32,
    pub effects: i32,
    pub subtitles: i32,
}

pub fn offhand_extras(
    player: &PlayerHud,
    [width, height]: [i32; 2],
    text_width: Option<i32>,
    bob: i32,
) -> Extras {
    let x = width / 2
        + if player.main_arm == Side::Right {
            -120
        } else {
            98
        };
    let y = height - SIZE - if text_width.is_some() { FONT_HEIGHT } else { 0 };
    Extras {
        text: text_width.map(|w| [x + SIZE / 2 - w / 2, y]),
        warning: [x + 7, y + bob - 9],
    }
}

pub fn mainhand_text(player: &PlayerHud, [width, height]: [i32; 2], text_width: i32) -> [i32; 2] {
    [
        width / 2 - 91 + i32::from(player.selected) * STEP + SIZE / 2 - text_width / 2,
        height - SIZE - 1,
    ]
}

pub fn bob_offset(intensity: i32, random: u32) -> i32 {
    if intensity <= 0 {
        return 0;
    }
    (random % intensity as u32) as i32 - intensity / 2 - intensity % 2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player() -> PlayerHud {
        let mut slots = [Gear::default(); 6];
        slots[0] = Gear {
            item: 1,
            damage: 350,
            max_damage: 363,
        };
        slots[3] = Gear {
            item: 2,
            damage: 0,
            max_damage: 429,
        };
        PlayerHud {
            slots,
            main_arm: Side::Right,
            selected: 0,
            attack_indicator_shown: false,
        }
    }

    #[test]
    fn vanilla_geometry_and_offhand_space() {
        let config = Config::default();
        let mut player = player();
        let hud = Layout::new(&config, &player, [640, 360], 0).unwrap();
        assert_eq!(
            hud.rect,
            Rect {
                x: 180,
                y: 338,
                w: 42,
                h: 22
            }
        );
        assert_eq!(
            hud.slots().collect::<Vec<_>>(),
            [(0, [180, 338]), (3, [200, 338])]
        );
        player.slots[5] = Gear {
            item: 3,
            ..Gear::default()
        };
        assert_eq!(
            Layout::new(&config, &player, [640, 360], 0).unwrap().rect.x,
            151
        );
        let right = Config {
            side: Side::Right,
            ..config
        };
        player.attack_indicator_shown = true;
        assert_eq!(
            Layout::new(&right, &player, [640, 360], 0).unwrap().rect.x,
            441
        );
    }

    #[test]
    fn visible_slots_and_thresholds() {
        let player = player();
        let mut config = Config {
            widget_shown: WidgetShown::DamagedPieces,
            reversed: true,
            ..Config::default()
        };
        let slots = |config: &Config| {
            Layout::new(config, &player, [640, 360], 0)
                .unwrap()
                .slots()
                .map(|(slot, _)| slot)
                .collect::<Vec<_>>()
        };
        assert_eq!(slots(&config), [0]);
        config.widget_shown = WidgetShown::IfAnyPresent;
        assert_eq!(slots(&config), [3, 2, 1, 0]);
        let empty = PlayerHud {
            slots: [Gear::default(); 6],
            ..player
        };
        assert!(Layout::new(&config, &empty, [640, 360], 0).is_none());
        config.widget_shown = WidgetShown::Always;
        assert_eq!(
            Layout::new(&config, &empty, [640, 360], 0)
                .unwrap()
                .slots()
                .count(),
            4
        );
    }

    #[test]
    fn durability_keeps_java_floor_and_full_percentage_is_blank() {
        let player = player();
        assert_eq!(
            player.slots[0]
                .durability_text(DurabilityDisplay::Numeric)
                .as_deref(),
            Some("13")
        );
        assert_eq!(
            player.slots[0]
                .durability_text(DurabilityDisplay::Percentage)
                .as_deref(),
            Some("3%")
        );
        assert_eq!(
            player.slots[3]
                .durability_text(DurabilityDisplay::Percentage)
                .as_deref(),
            Some("")
        );
        assert_eq!(player.slots[3].bar_color(), 0xff00ff00);
        assert_eq!(
            [bob_offset(3, 0), bob_offset(3, 1), bob_offset(3, 2)],
            [-2, -1, 0]
        );
    }

    #[test]
    fn overlay_shifts_and_vertical_extras() {
        let mut config = Config {
            anchor: Anchor::TopCenter,
            durability_display: DurabilityDisplay::Numeric,
            offset_y: 5,
            ..Config::default()
        };
        let hud = Layout::new(&config, &player(), [640, 360], 0).unwrap();
        assert_eq!(hud.pushes(&config).boss, 47);
        assert_eq!(
            hud.extras([20, 40], Some(12), -1),
            Extras {
                text: Some([25, 62]),
                warning: [27, 71]
            }
        );
        config.orientation = Orientation::Vertical;
        config.anchor = Anchor::Bottom;
        config.side = Side::Right;
        let hud = Layout::new(&config, &player(), [640, 360], 0).unwrap();
        assert_eq!(hud.pushes(&config).subtitles, 17);
        assert_eq!(
            hud.extras([20, 40], Some(12), -1),
            Extras {
                text: Some([7, 46]),
                warning: [-3, 46]
            }
        );
    }

    #[test]
    fn pieces_cover_each_slot_and_retain_endcaps() {
        let config = Config {
            widget_shown: WidgetShown::Always,
            ..Config::default()
        };
        let layout = Layout::new(&config, &player(), [640, 360], 0).unwrap();
        let mut pieces = Vec::new();
        layout.background(Style::Rounded, |slice| pieces.push(slice));
        assert_eq!(
            pieces.iter().map(|s| (s.x, s.src.w)).collect::<Vec<_>>(),
            [(0, 21), (21, 20), (41, 20), (61, 21)]
        );
    }
}
