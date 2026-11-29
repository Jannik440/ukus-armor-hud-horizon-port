mod config;
pub mod hud;
mod settings;
mod sound;

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use config::{Config, Side, WidgetShown};
use hud::{Gear, Layout, PlayerHud, Sprite};
use mod_api::{
    ClientHost, ClientTickPostEvent, Command, CommandEvent, ConfigFile, ConfigKind,
    ConfigLoadingEvent, ConfigPath, ConfigReloadingEvent, DrawContext, EquipmentSlot, Flow,
    GuiLayerPostEvent, Hooks, HostSide, ItemKey, ItemResource, ItemStack, KeyRegistration,
    RegisterClientCommandsEvent, RegisterConfigsEvent, Registrar, RegistrationContext,
    ScreenCharTypedPreEvent, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenRenderPostEvent, SoundPlay, SoundSource,
};

const CAN_SHIFT: bool = false;
const ID: &str = "ukus_armor_hud";
const CONFIG: &str = "ukus_armor_hud.toml";
const WARN: &str = "ukus_armor_hud:gui/sprites/armor_warning";
static MAX_DAMAGE: OnceLock<mod_api::ComponentId> = OnceLock::new();
const BREAK_SOUND: &str = "ukus_armor_hud:armor_breaking";
const COLLECT: [EquipmentSlot; 6] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
    EquipmentSlot::MainHand,
    EquipmentSlot::OffHand,
];
const EMPTY: [&str; 4] = [
    "gui/sprites/container/slot/helmet",
    "gui/sprites/container/slot/chestplate",
    "gui/sprites/container/slot/leggings",
    "gui/sprites/container/slot/boots",
];

struct Snapshot {
    player: PlayerHud,
    stacks: [Option<ItemStack>; 6],
    spectator: bool,
}

#[derive(Default)]
struct ArmorHud {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    config: Config,
    item_keys: HashMap<ItemKey, u32>,
    warning: sound::BreakWarning,
    settings: settings::Settings,
    open_requested: bool,
    close_requested: bool,
    reset_requested: bool,
    notice: Option<(Instant, &'static str)>,
    random: u32,
}

#[mod_api::horizon_mod]
impl Hooks for ArmorHud {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (id, label) in [
            ("toggle", "armorhud.keybind.toggle"),
            ("settings", "armorhud.config"),
        ] {
            r.register_key_mapping(
                KeyRegistration::new(id, "key.keyboard.unknown")
                    .label(label)
                    .category("key.category.ukus_armor_hud.key"),
            );
        }
    }

    fn register_configs(&self, _: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(
            mod_api::Config::new(ID, ConfigKind::Client, &Config::default().to_toml()).file(CONFIG),
        );
    }

    fn config_loading(&self, _: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        self.load_config(event.config);
    }

    fn config_reloading(&self, _: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        self.load_config(event.config);
    }

    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("ukuarmorhud"));
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        if host.on(ID) && event.command.trim_start_matches('/').trim() == "ukuarmorhud" {
            self.state.lock().unwrap().open_requested = true;
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !host.on(ID) {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if host.consume_click(ID, "toggle") {
            state.config.enabled = !state.config.enabled;
            let message = if state.config.enabled {
                "Armor Hud toggled ON"
            } else {
                "Armor Hud toggled OFF"
            };
            state.notice = Some((Instant::now() + Duration::from_secs(3), message));
        }
        if host.consume_click(ID, "settings") {
            state.open_requested = true;
        }
        if std::mem::take(&mut state.close_requested) {
            let reset = std::mem::take(&mut state.reset_requested);
            drop(state);
            host.mod_screen_close(ID);
            if reset {
                self.reset_notification(host);
            }
            return;
        }
        if state.open_requested && host.playing() {
            state.open_requested = false;
            state.settings = settings::Settings::default();
            drop(state);
            host.mod_screen_open(ID);
            return;
        }
        if state.config.play_break_sound
            && let Some(snapshot) = state.snapshot(host)
            && state.break_warning(&snapshot.player)
            && let Some(camera) = host.camera()
        {
            let sound = SoundPlay::at(BREAK_SOUND, SoundSource::Players, camera.position);
            if host.play_local_sound(&sound, 0).is_none() {
                eprintln!("[{ID}] could not play {BREAK_SOUND}");
            }
        }
    }

    // SDK_LAYER_SHIFT
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer != "minecraft:hotbar" || !host.on(ID) {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if state.config.enabled
            && let Some(snapshot) = state.snapshot(host)
            && !snapshot.spectator
        {
            let viewport = size(event.draw);
            state.draw_armor(host, event.draw, &snapshot, viewport);
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut mod_api::RenderGuiPostEvent<'_>) {
        if !host.on(ID) {
            return;
        }
        let mut state = self.state.lock().unwrap();
        let [width, height] = size(event.draw);
        if state.config.enabled
            && let Some(snapshot) = state.snapshot(host)
        {
            state.draw_hands(event.draw, &snapshot.player, [width, height]);
        }
        if let Some((_, text)) = state.notice.filter(|(until, _)| Instant::now() < *until) {
            let x = (width as f32 - event.draw.text_width(text)) / 2.0;
            event
                .draw
                .text(text, [x, height as f32 - 65.0], 0xffffffff, true);
        }
    }

    fn menu_background(&self, host: &dyn ClientHost, event: &mut mod_api::MenuBackgroundEvent<'_>) {
        if host.mod_screen() == Some(ID)
            && host.local_player().is_some()
            && host.gui_options().menu_blur > 0
        {
            *event.radius = Some(host.gui_options().menu_blur as f32);
        }
    }

    fn screen_closing(&self, host: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        if event.screen.id == "mod" && host.mod_screen() == Some(ID) {
            self.state.lock().unwrap().settings = settings::Settings::default();
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some(ID) {
            let mut state = self.state.lock().unwrap();
            let State {
                settings, config, ..
            } = &mut *state;
            settings.draw(host, event.draw, event.screen.mouse, config);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut state = self.state.lock().unwrap();
        let State {
            settings, config, ..
        } = &mut *state;
        let action = settings.click(
            host,
            screen_size(event.screen),
            event.screen.mouse,
            event.button,
            event.modifiers,
            config,
        );
        state.settings_action(host, action);
        Flow::Cancel
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        self.state.lock().unwrap().settings.release(event.button);
        Flow::Cancel
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut state = self.state.lock().unwrap();
        let State {
            settings, config, ..
        } = &mut *state;
        settings.drag(
            host,
            screen_size(event.screen),
            event.screen.mouse,
            event.button,
            config,
        );
        Flow::Cancel
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut state = self.state.lock().unwrap();
        let State {
            settings, config, ..
        } = &mut *state;
        let action = settings.key(host, event.key, event.modifiers, config);
        state.settings_action(host, action);
        Flow::Cancel
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut state = self.state.lock().unwrap();
        let State {
            settings, config, ..
        } = &mut *state;
        settings.character(host, event.c, config);
        Flow::Cancel
    }
}

impl ArmorHud {
    fn reset_notification(&self, _host: &mut dyn ClientHost) {
        // SDK_RESET_NOTIFICATION
        self.state.lock().unwrap().notice = Some((
            Instant::now() + Duration::from_secs(3),
            "Sucessfully reset config!",
        ));
    }

    fn load_config(&self, file: &ConfigFile) {
        if file.mod_id == ID && file.file == CONFIG {
            match Config::from_toml(&file.text) {
                Ok(config) => self.state.lock().unwrap().config = config,
                Err(error) => eprintln!("[{ID}] {CONFIG}: {error}"),
            }
        }
    }
}

impl State {
    fn save(&self, host: &dyn ClientHost) {
        let path = ConfigPath::new(CONFIG).expect("valid mod-owned path");
        if let Err(error) = host
            .config_files()
            .write(&path, self.config.to_toml().as_bytes())
        {
            eprintln!("[{ID}] saving {CONFIG}: {error}");
        }
    }

    fn settings_action(&mut self, host: &dyn ClientHost, action: settings::Action) {
        match action {
            settings::Action::Close { save } => {
                if save {
                    self.save(host);
                }
                self.close_requested = true;
            }
            settings::Action::Reset => {
                self.config = Config::default();
                self.save(host);
                self.reset_requested = true;
                self.close_requested = true;
            }
            settings::Action::None => {}
        }
    }

    fn snapshot(&mut self, host: &dyn ClientHost) -> Option<Snapshot> {
        let player = host.local_player()?;
        let camera = host.camera_entity()?;
        let options = host.gui_options();
        let (stacks, main_hand_left, selected, attack_indicator_shown) =
            if camera == player.entity() {
                let living = host.living(camera)?;
                let attack_indicator_shown = options.attack_indicator == 2
                    && player
                        .attack_strength_scale(host, 0.0)
                        .is_some_and(|value| value < 1.0);
                (
                    COLLECT.map(|slot| living.equipment(host, slot)),
                    options.main_hand_left,
                    player.selected_slot(host).unwrap_or(0) as u8,
                    attack_indicator_shown,
                )
            } else {
                // SDK_OBSERVED_PLAYER
                return None;
            };
        let slots = std::array::from_fn(|index| {
            let Some(stack) = &stacks[index] else {
                return Gear::default();
            };
            let next_key = self.item_keys.len() as u32 + 1;
            let item = *self.item_keys.entry(stack.item()).or_insert(next_key);
            let resource = ItemResource::of(stack);
            let max_damage = if resource.damageable(host) {
                let component = MAX_DAMAGE.get_or_init(|| {
                    mod_api::ComponentId::new("minecraft:max_damage").expect("valid component")
                });
                match resource.component(component) {
                    Some(mod_api::Tag::Int(value)) => value,
                    _ => host.max_damage(stack.item()).unwrap_or_default() as i32,
                }
            } else {
                0
            };
            Gear {
                item,
                damage: stack.damage().min(i32::MAX as u32) as i32,
                max_damage,
            }
        });
        Some(Snapshot {
            player: PlayerHud {
                slots,
                main_arm: if main_hand_left {
                    Side::Left
                } else {
                    Side::Right
                },
                selected,
                attack_indicator_shown,
            },
            stacks,
            spectator: player.is_spectator(host).unwrap_or(false),
        })
    }

    fn break_warning(&mut self, player: &PlayerHud) -> bool {
        self.warning.update(&self.config, &player.slots)
    }

    fn bob(&mut self, needed: bool) -> i32 {
        if !needed || self.config.warning_bob_intensity <= 0 {
            return 0;
        }
        self.random = self
            .random
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        hud::bob_offset(self.config.warning_bob_intensity, self.random)
    }

    fn draw_armor(
        &mut self,
        _host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        snapshot: &Snapshot,
        size: [i32; 2],
    ) {
        if let Some(layout) = Layout::new(&self.config, &snapshot.player, size, 0) {
            draw_background(draw, &layout, self.config.style);
            for (index, [x, y]) in layout.slots() {
                let at = [x.saturating_add(3) as f32, y.saturating_add(3) as f32];
                if let Some(stack) = &snapshot.stacks[index] {
                    // SDK_ITEM_POP
                    draw.gui_draw_item_with(stack, at, None);
                } else if self.config.icons_shown
                    && matches!(
                        self.config.widget_shown,
                        WidgetShown::Always | WidgetShown::IfAnyPresent
                    )
                {
                    draw.sprite(
                        EMPTY[index],
                        [0.0, 0.0, 16.0, 16.0],
                        [at[0], at[1], 16.0, 16.0],
                        None,
                    );
                }
                let gear = snapshot.player.slots[index];
                let text = gear.durability_text(self.config.durability_display);
                let warning = self.config.warning_shown && gear.warns(&self.config);
                let text_width = text.as_deref().map(|text| draw.text_width(text) as i32);
                let extras = layout.extras([x, y], text_width, self.bob(warning));
                draw_extras(draw, gear, text.as_deref(), extras, warning);
            }
        }
    }

    fn draw_hands(&mut self, draw: &mut dyn DrawContext, player: &PlayerHud, size: [i32; 2]) {
        let offhand = player.slots[5];
        if self.config.offhand_durability && offhand.damageable() {
            let text = offhand.durability_text(self.config.durability_display);
            let warning = self.config.warning_shown && offhand.warns(&self.config);
            let text_width = text.as_deref().map(|text| draw.text_width(text) as i32);
            let extras = hud::offhand_extras(player, size, text_width, self.bob(warning));
            draw_extras(draw, offhand, text.as_deref(), extras, warning);
        }
        let mainhand = player.slots[4];
        if self.config.mainhand_durability
            && let Some(text) = mainhand.durability_text(self.config.durability_display)
        {
            let [x, y] = hud::mainhand_text(player, size, draw.text_width(&text) as i32);
            for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                draw.text(&text, [(x + dx) as f32, (y + dy) as f32], 0xff000000, false);
            }
            draw.text(&text, [x as f32, y as f32], mainhand.bar_color(), false);
        }
    }
}

fn size(draw: &dyn DrawContext) -> [i32; 2] {
    draw.size().map(|value| value as i32)
}

fn draw_background(draw: &mut dyn DrawContext, layout: &Layout, style: config::Style) {
    layout.background(style, |slice| {
        let name = match slice.sprite {
            Sprite::Hotbar => "gui/sprites/hud/hotbar",
            Sprite::Offhand => "gui/sprites/hud/hotbar_offhand_left",
        };
        let src = slice.src;
        let base = layout.rect;
        // SDK_VERTICAL_START
        if layout.vertical {
            // DrawContext accepts axis-aligned source rectangles. Map source texels
            // through the original quarter turn, preserving the active resource pack.
            for u in 0..src.w {
                for v in 0..src.h {
                    draw.sprite(
                        name,
                        [(src.x + u) as f32, (src.y + v) as f32, 1.0, 1.0],
                        [
                            base.x.saturating_add(src.h - 1 - v) as f32,
                            base.y.saturating_add(slice.x + u) as f32,
                            1.0,
                            1.0,
                        ],
                        None,
                    );
                }
            }
        // SDK_VERTICAL_END
        } else {
            draw.sprite(
                name,
                [src.x as f32, src.y as f32, src.w as f32, src.h as f32],
                [
                    base.x.saturating_add(slice.x) as f32,
                    base.y as f32,
                    src.w as f32,
                    src.h as f32,
                ],
                None,
            );
        }
    });
}

fn draw_extras(
    draw: &mut dyn DrawContext,
    gear: Gear,
    text: Option<&str>,
    extras: hud::Extras,
    warning: bool,
) {
    if let (Some(text), Some(at)) = (text, extras.text) {
        draw.text(text, at.map(|value| value as f32), gear.bar_color(), true);
    }
    if warning {
        let [x, y] = extras.warning;
        draw.sprite(
            WARN,
            [0.0, 0.0, 8.0, 8.0],
            [x as f32, y as f32, 8.0, 8.0],
            None,
        );
    }
}

fn screen_size(screen: &mod_api::ScreenView<'_>) -> [f32; 2] {
    [screen.rect[2], screen.rect[3]]
}
