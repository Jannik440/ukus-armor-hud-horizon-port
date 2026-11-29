use crate::{config::Config, hud::Gear};

#[derive(Clone, Copy, Debug, Default)]
pub struct Damage {
    pub item: u32,
    pub value: i32,
}

#[derive(Default)]
pub struct BreakWarning {
    previous: [Damage; 6],
}

impl BreakWarning {
    /// Slot order matches the Java inventory menu, then main hand and offhand.
    pub fn update(&mut self, config: &Config, slots: &[Gear; 6]) -> bool {
        if !config.play_break_sound {
            return false;
        }
        for (index, (previous, gear)) in self.previous.iter_mut().zip(slots).enumerate() {
            let last = std::mem::replace(
                previous,
                Damage {
                    item: gear.item,
                    value: gear.damage,
                },
            );
            let slot_enabled = match index {
                4 => config.mainhand_durability && last.item == gear.item,
                5 => config.offhand_durability,
                _ => true,
            };
            if slot_enabled && last.value != gear.damage && gear.warns(config) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_once_per_tick_and_skips_main_hand_item_changes() {
        let config = Config {
            mainhand_durability: true,
            ..Config::default()
        };
        let worn = Gear {
            item: 1,
            damage: 99,
            max_damage: 100,
        };
        let mut slots = [Gear::default(); 6];
        slots[0] = worn;
        slots[1] = worn;
        slots[4] = worn;
        let mut sound = BreakWarning::default();
        assert!(sound.update(&config, &slots));
        assert!(sound.update(&config, &slots));
        assert!(!sound.update(&config, &slots));
        slots[4].damage = 98;
        assert!(sound.update(&config, &slots));
        slots[4].item = 2;
        slots[4].damage = 97;
        assert!(!sound.update(&config, &slots));
    }
}
