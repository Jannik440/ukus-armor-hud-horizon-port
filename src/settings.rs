use mod_api::{
    ClientHost, DrawContext, SoundPlay, Text,
    client::widgets::{Outcome, TextField, WidgetId, Widgets},
};
use std::time::Instant;

use crate::config::{Config, DurabilityDisplay, OffhandSlotBehavior, WidgetShown};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Enabled,
    Style,
    Visibility,
    OffhandSlot,
    Durability,
    Reversed,
    Icons,
    Offhand,
    Mainhand,
    Anchor,
    Side,
    Orientation,
    Bossbars,
    Effects,
    Subtitles,
    OffsetX,
    OffsetY,
    Sound,
    Warning,
    Bob,
    Threshold,
    Percentage,
}

use Field::*;

const TABS: [(&str, &[Field]); 3] = [
    (
        "Style",
        &[
            Enabled,
            Style,
            Visibility,
            OffhandSlot,
            Durability,
            Reversed,
            Icons,
            Offhand,
            Mainhand,
        ],
    ),
    (
        "Position",
        &[
            Anchor,
            Side,
            Orientation,
            Bossbars,
            Effects,
            Subtitles,
            OffsetX,
            OffsetY,
        ],
    ),
    ("Warning", &[Sound, Warning, Bob, Threshold, Percentage]),
];

impl Field {
    fn active(self) -> bool {
        crate::CAN_SHIFT || !matches!(self, Bossbars | Effects | Subtitles)
    }

    fn label(self) -> &'static str {
        match self {
            Enabled => "Enabled",
            Style => "Style",
            Visibility => "Show Widget",
            OffhandSlot => "Offhand Slot",
            Durability => "Durability Display",
            Reversed => "Reversed",
            Icons => "Show Icons",
            Offhand => "Show Offhand Durability",
            Mainhand => "Show Main Hand Durability",
            Anchor => "Anchor",
            Side => "Side",
            Orientation => "Orientation",
            Bossbars => "Push Bossbars",
            Effects => "Push Effect Icons",
            Subtitles => "Push Subtitles",
            OffsetX => "X Offset",
            OffsetY => "Y Offset",
            Sound => "Play Breaking Sound",
            Warning => "Show Warning",
            Bob => "Icon Bob Intensity",
            Threshold | Percentage => "Min Durability",
        }
    }
    fn boolean(self, c: &mut Config) -> Option<&mut bool> {
        Some(match self {
            Enabled => &mut c.enabled,
            Reversed => &mut c.reversed,
            Icons => &mut c.icons_shown,
            Offhand => &mut c.offhand_durability,
            Mainhand => &mut c.mainhand_durability,
            Bossbars => &mut c.push_bossbars,
            Effects => &mut c.push_status_effect_icons,
            Subtitles => &mut c.push_subtitles,
            Sound => &mut c.play_break_sound,
            Warning => &mut c.warning_shown,
            _ => return None,
        })
    }
    fn input_index(self) -> Option<usize> {
        Some(match self {
            OffsetX => 0,
            OffsetY => 1,
            Bob => 2,
            Threshold => 3,
            _ => return None,
        })
    }
    fn numeric(self, c: &mut Config) -> Option<&mut i32> {
        Some(match self {
            OffsetX => &mut c.offset_x,
            OffsetY => &mut c.offset_y,
            Bob => &mut c.warning_bob_intensity,
            Threshold => &mut c.min_durability_value,
            _ => return None,
        })
    }
    fn value(self, c: &Config) -> String {
        let mut copy = c.clone();
        if let Some(enabled) = self.boolean(&mut copy) {
            return if *enabled { "ON" } else { "OFF" }.to_owned();
        }
        if let Some(value) = self.numeric(&mut copy) {
            return value.to_string();
        }
        let label = match self {
            Style => match c.style {
                crate::config::Style::Hotbar => "Hotbar",
                crate::config::Style::RoundedCorners => "Rounded Corners",
                crate::config::Style::Rounded => "Rounded",
                crate::config::Style::None => "None",
            },
            Visibility => match c.widget_shown {
                WidgetShown::Always => "Always",
                WidgetShown::IfAnyPresent => "If Any Present",
                WidgetShown::NotEmpty => "Not Empty",
                WidgetShown::DamagedPieces => "Damaged Pieces",
            },
            OffhandSlot => match c.offhand_slot_behavior {
                OffhandSlotBehavior::AlwaysIgnore => "Always Ignore",
                OffhandSlotBehavior::Adhere => "Adhere",
                OffhandSlotBehavior::AlwaysLeaveSpace => "Always Leave Space",
            },
            Durability => match c.durability_display {
                DurabilityDisplay::Bar => "Bar",
                DurabilityDisplay::Numeric => "Numeric",
                DurabilityDisplay::Percentage => "Percentage",
            },
            Anchor => match c.anchor {
                crate::config::Anchor::TopCenter => "Top Center",
                crate::config::Anchor::Top => "Top",
                crate::config::Anchor::VertCenter => "Vertical Center",
                crate::config::Anchor::Bottom => "Bottom",
                crate::config::Anchor::Hotbar => "Hotbar",
            },
            Side => match c.side {
                crate::config::Side::Left => "Left",
                crate::config::Side::Right => "Right",
            },
            Orientation => match c.orientation {
                crate::config::Orientation::Horizontal => "Horizontal",
                crate::config::Orientation::Vertical => "Vertical",
            },
            Percentage => {
                return format!("{}%", (100.0 * c.min_durability_percentage).round() as i32);
            }
            _ => unreachable!("all fields have values"),
        };
        label.to_owned()
    }
    fn cycle(self, c: &mut Config, backwards: bool) {
        if !self.active() {
            return;
        }
        if let Some(value) = self.boolean(c) {
            *value = !*value;
            return;
        }
        match self {
            Style => c.style = c.style.cycle(backwards),
            Visibility => c.widget_shown = c.widget_shown.cycle(backwards),
            OffhandSlot => c.offhand_slot_behavior = c.offhand_slot_behavior.cycle(backwards),
            Durability => c.durability_display = c.durability_display.cycle(backwards),
            Anchor => c.anchor = c.anchor.cycle(backwards),
            Side => c.side = c.side.cycle(backwards),
            Orientation => c.orientation = c.orientation.cycle(backwards),
            _ => {}
        }
    }
}

#[derive(Default)]
pub struct Settings {
    tab: usize,
    focus: Option<usize>,
    editing: Option<Field>,
    inputs: [Option<Input>; 4],
    dragging: bool,
    tooltip_since: Option<((usize, usize), Instant)>,
}

struct Tooltip {
    widget: usize,
    rect: [f32; 4],
    lines: Vec<Text>,
}

struct Input {
    widgets: Widgets,
    id: WidgetId,
}

impl Input {
    fn new(field: Field, rect: [f32; 4], config: &Config) -> Self {
        let mut widgets = Widgets::new();
        let mut text = TextField::new(rect, 1000);
        text.message = field.label().to_owned();
        text.set_value(&field.value(config));
        let id = widgets.add_text_field(text);
        Self { widgets, id }
    }

    fn text(&self) -> &TextField {
        self.widgets
            .text_field(self.id)
            .expect("registered text field")
    }

    fn text_mut(&mut self) -> &mut TextField {
        self.widgets
            .text_field_mut(self.id)
            .expect("registered text field")
    }
}

pub enum Action {
    None,
    Close { save: bool },
    Reset,
}

impl Settings {
    fn fields(&self) -> &'static [Field] {
        TABS[self.tab].1
    }

    pub fn draw(
        &mut self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        mouse: [f32; 2],
        config: &Config,
    ) {
        let size = draw.size();
        let in_world = host.local_player().is_some();
        draw.draw_menu_background([0.0, 0.0, size[0], size[1]], in_world);
        let [w, h] = size;
        let left = tab_rect(size, 0)[0];
        let right = w - left;
        draw.sprite(
            "gui/header_separator",
            [0.0, 0.0, 32.0, 2.0],
            [0.0, 22.0, left, 2.0],
            None,
        );
        draw.sprite(
            "gui/header_separator",
            [0.0, 0.0, 32.0, 2.0],
            [right, 22.0, left, 2.0],
            None,
        );
        draw.sprite(
            "gui/footer_separator",
            [0.0, 0.0, 32.0, 2.0],
            [0.0, h - 38.0, w, 2.0],
            None,
        );
        for (index, (name, _)) in TABS.iter().enumerate() {
            let rect = tab_rect(size, index);
            let selected = index == self.tab;
            let sprite = match (selected, contains(rect, mouse)) {
                (true, true) => "gui/sprites/widget/tab_selected_highlighted",
                (true, false) => "gui/sprites/widget/tab_selected",
                (false, true) => "gui/sprites/widget/tab_highlighted",
                (false, false) => "gui/sprites/widget/tab",
            };
            let y = rect[1] + if selected { 0.0 } else { 4.0 };
            draw.gui_nine_slice(sprite, [rect[0], y, rect[2], 24.0 - y], 0xffffffff);
            let center = rect[0] + rect[2] / 2.0;
            centered(
                draw,
                name,
                center,
                if selected { 7.0 } else { 9.0 },
                0xffffffff,
            );
            if selected {
                let width = draw.text_width(name);
                draw.fill([center - width / 2.0, 21.0, width, 1.0], 0xffffffff);
            }
        }
        let mut tooltip = None;
        for (index, field) in self.fields().iter().copied().enumerate() {
            let rect = field_rect(size, index, self.fields().len());
            let label = field.label();
            let value = field.value(config);
            let hovered = contains(rect, mouse) || self.focus == Some(index);
            if field == Percentage {
                draw.gui_nine_slice(
                    if hovered {
                        "gui/sprites/widget/slider_highlighted"
                    } else {
                        "gui/sprites/widget/slider"
                    },
                    rect,
                    0xffffffff,
                );
                let amount = config.min_durability_percentage.clamp(0.0, 1.0) as f32;
                let knob = [rect[0] + (rect[2] - 8.0) * amount, rect[1], 8.0, 20.0];
                draw.gui_nine_slice(
                    if hovered {
                        "gui/sprites/widget/slider_handle_highlighted"
                    } else {
                        "gui/sprites/widget/slider_handle"
                    },
                    knob,
                    0xffffffff,
                );
                centered(
                    draw,
                    &format!("{label}: {value}"),
                    rect[0] + rect[2] / 2.0,
                    rect[1] + 6.0,
                    0xffffffff,
                );
            } else if let Some(input_index) = field.input_index() {
                let input =
                    self.inputs[input_index].get_or_insert_with(|| Input::new(field, rect, config));
                let [x, y, width, _] = rect;
                let entry = input.text_mut();
                entry.rect = rect;
                entry.text_color = if entry.value().parse::<i32>().is_ok() {
                    0xffe0e0e0
                } else {
                    0xffdf5050
                };
                let text_width = draw.text_width(entry.value());
                let _ = input.widgets.draw(draw, host, mouse);
                let label_width = draw.text_width(label);
                if text_width + label_width + 8.0 < width {
                    draw.text(
                        label,
                        [x + width - label_width - 4.0, y + 6.0],
                        0xff808080,
                        true,
                    );
                }
                if hovered {
                    tooltip = Some(Tooltip {
                        widget: index,
                        rect,
                        lines: vec![Text::literal(label)],
                    });
                }
            } else {
                button(
                    draw,
                    rect,
                    &format!("{label}: {value}"),
                    field.active(),
                    hovered,
                );
                if !field.active() && contains(rect, mouse) {
                    tooltip = Some(Tooltip {
                        widget: index,
                        rect,
                        lines: vec![Text::literal("Requires the Horizon HUD layer extension.")],
                    });
                }
            }
        }
        let reset = footer_rect(size, false);
        button(
            draw,
            reset,
            "Reset To Default",
            true,
            contains(reset, mouse) || self.focus == Some(self.fields().len()),
        );
        let done = footer_rect(size, true);
        button(
            draw,
            done,
            "Done",
            self.valid(),
            contains(done, mouse) || self.focus == Some(self.fields().len() + 1),
        );
        let done_index = self.fields().len() + 1;
        if (contains(done, mouse) || self.focus == Some(done_index)) && !self.valid() {
            tooltip = Some(Tooltip {
                widget: done_index,
                rect: done,
                lines: vec![
                    Text::literal(format!(
                        "Some of the values entered in the config are invalid: {}.",
                        self.invalid_fields().join(", ")
                    )),
                    Text::literal(
                        "You can still exit by pressing ESC, but the config won't be saved.",
                    ),
                ],
            });
        }
        if let Some(tooltip) = tooltip {
            let target = (self.tab, tooltip.widget);
            if let Some((_, since)) = self
                .tooltip_since
                .filter(|(previous, _)| *previous == target)
            {
                if since.elapsed().as_millis() != 0 {
                    // SDK_WIDGET_TOOLTIP
                    if contains(tooltip.rect, mouse) {
                        let _ = draw.gui_tooltip(&tooltip.lines, mouse);
                    }
                }
            } else {
                self.tooltip_since = Some((target, Instant::now()));
            }
        } else {
            self.tooltip_since = None;
        }
    }

    pub fn click(
        &mut self,
        host: &dyn ClientHost,
        size: [f32; 2],
        mouse: [f32; 2],
        button: i32,
        modifiers: u32,
        config: &mut Config,
    ) -> Action {
        if button != 0 {
            return Action::None;
        }
        if contains(footer_rect(size, false), mouse) {
            click_sound(host);
            return Action::Reset;
        }
        if contains(footer_rect(size, true), mouse) {
            return if self.valid() {
                click_sound(host);
                Action::Close { save: true }
            } else {
                Action::None
            };
        }
        if let Some(tab) = (0..TABS.len()).find(|&index| contains(tab_rect(size, index), mouse)) {
            if tab != self.tab {
                click_sound(host);
                self.set_tab(host, tab);
            }
            return Action::None;
        }
        let fields = self.fields();
        let Some(index) =
            (0..fields.len()).find(|&index| contains(field_rect(size, index, fields.len()), mouse))
        else {
            self.focus = None;
            self.blur_input(host);
            return Action::None;
        };
        let field = fields[index];
        if self.editing != Some(field) {
            self.blur_input(host);
        }
        self.focus = Some(index);
        if field == Percentage {
            self.dragging = true;
            self.update_slider(size, mouse[0], config);
        } else if let Some(input_index) = field.input_index() {
            let rect = field_rect(size, index, fields.len());
            let input =
                self.inputs[input_index].get_or_insert_with(|| Input::new(field, rect, config));
            input.widgets.mouse_pressed(host, mouse, button, modifiers);
            self.editing = Some(field);
        } else if field.active() {
            click_sound(host);
            field.cycle(config, modifiers & 1 != 0);
        }
        Action::None
    }

    pub fn drag(
        &mut self,
        host: &dyn ClientHost,
        size: [f32; 2],
        mouse: [f32; 2],
        button: i32,
        config: &mut Config,
    ) {
        if let Some((_, input)) = self.focused_input() {
            input.widgets.mouse_dragged(host, mouse, button);
        } else if button == 0 && self.dragging {
            self.update_slider(size, mouse[0], config);
        }
    }

    pub fn release(&mut self, button: i32) {
        if let Some((_, input)) = self.focused_input() {
            input.widgets.mouse_released(button);
        }
        if button == 0 {
            self.dragging = false;
        }
    }

    fn update_slider(&self, size: [f32; 2], x: f32, config: &mut Config) {
        if let Some(index) = self.focus {
            let [left, _, width, _] = field_rect(size, index, self.fields().len());
            let progress = f64::from(((x - left - 4.0) / (width - 8.0)).clamp(0.0, 1.0));
            config.min_durability_percentage = (progress * 100.0).ceil() / 100.0;
        }
    }

    pub fn key(
        &mut self,
        host: &dyn ClientHost,
        key: &str,
        modifiers: u32,
        config: &mut Config,
    ) -> Action {
        let fields = self.fields();
        let backwards = modifiers & 1 != 0;
        match key {
            "key.keyboard.escape" => return Action::Close { save: self.valid() },
            "key.keyboard.tab" => {
                self.blur_input(host);
                let count = fields.len() + 2;
                let step = if backwards { count - 1 } else { 1 };
                let mut index = self
                    .focus
                    .map_or(if backwards { count - 1 } else { 0 }, |index| {
                        (index + step) % count
                    });
                while fields.get(index).is_some_and(|field| !field.active()) {
                    index = (index + step) % count;
                }
                self.focus = Some(index);
                self.focus_field(host, fields.get(index).copied());
                return Action::None;
            }
            _ => {}
        }
        if let Some((field, input)) = self.focused_input() {
            match input.widgets.key_pressed(host, key, modifiers) {
                Outcome::Changed(_) => Self::assign(field, input, config),
                Outcome::Submitted(_) => self.blur_input(host),
                _ => {}
            }
            return Action::None;
        }
        match key {
            "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.space" => {
                let Some(index) = self.focus else {
                    return Action::None;
                };
                let Some(field) = fields.get(index).copied() else {
                    return if index == fields.len() {
                        click_sound(host);
                        Action::Reset
                    } else if self.valid() {
                        click_sound(host);
                        Action::Close { save: true }
                    } else {
                        Action::None
                    };
                };
                if field.input_index().is_some() {
                    self.focus_field(host, Some(field));
                } else if field.active() && field != Percentage {
                    click_sound(host);
                    field.cycle(config, backwards);
                }
            }
            "key.keyboard.left" | "key.keyboard.right" => {
                let left = key.ends_with("left");
                if self.focus.and_then(|i| fields.get(i)) == Some(&Percentage) {
                    let delta = if left { -0.01 } else { 0.01 };
                    config.min_durability_percentage =
                        (config.min_durability_percentage + delta).clamp(0.0, 1.0);
                } else {
                    let offset = if left { TABS.len() - 1 } else { 1 };
                    self.set_tab(host, (self.tab + offset) % TABS.len());
                }
            }
            _ => {}
        }
        Action::None
    }

    pub fn character(&mut self, host: &dyn ClientHost, ch: char, config: &mut Config) {
        if let Some((field, input)) = self.focused_input()
            && let Outcome::Changed(_) = input.widgets.char_typed(host, ch)
        {
            Self::assign(field, input, config);
        }
    }

    fn assign(field: Field, input: &Input, config: &mut Config) {
        if let Ok(value) = input.text().value().parse::<i32>() {
            *field.numeric(config).expect("numeric field") = value;
        }
    }

    fn focused_input(&mut self) -> Option<(Field, &mut Input)> {
        let field = self.editing?;
        let input = self.inputs[field.input_index()?].as_mut()?;
        Some((field, input))
    }

    fn focus_field(&mut self, host: &dyn ClientHost, field: Option<Field>) {
        if let Some(field) = field
            && let Some(index) = field.input_index()
            && let Some(input) = self.inputs[index].as_mut()
        {
            input.widgets.set_focus(host, Some(input.id));
            self.editing = Some(field);
        }
    }

    fn blur_input(&mut self, host: &dyn ClientHost) {
        if let Some((_, input)) = self.focused_input() {
            input.widgets.set_focus(host, None);
        }
        self.editing = None;
    }

    fn set_tab(&mut self, host: &dyn ClientHost, tab: usize) {
        self.blur_input(host);
        self.tab = tab;
        self.focus = None;
        self.dragging = false;
    }

    fn valid(&self) -> bool {
        self.inputs
            .iter()
            .flatten()
            .all(|input| input.text().value().parse::<i32>().is_ok())
    }

    fn invalid_fields(&self) -> Vec<&'static str> {
        [OffsetX, OffsetY, Bob, Threshold]
            .into_iter()
            .zip(&self.inputs)
            .filter_map(|(field, input)| {
                input
                    .as_ref()
                    .filter(|input| input.text().value().parse::<i32>().is_err())
                    .map(|_| field.label())
            })
            .collect()
    }
}

fn click_sound(host: &dyn ClientHost) {
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
}

fn tab_rect([width, _]: [f32; 2], index: usize) -> [f32; 4] {
    let w = ((width.min(400.0) - 28.0) / 3.0).floor();
    let x = ((width - w * 3.0) / 4.0).ceil() * 2.0;
    [x + index as f32 * w, 0.0, w, 24.0]
}

fn field_rect([width, height]: [f32; 2], index: usize, count: usize) -> [f32; 4] {
    let w = (width - 8.0).min(210.0);
    let grid_height = (count * 24 - 4) as f32;
    let top = 24.0
        + ((height - 36.0 - 24.0 - grid_height) / 6.0)
            .floor()
            .max(0.0);
    [
        ((width - w) / 2.0).floor(),
        top + index as f32 * 24.0,
        w,
        20.0,
    ]
}

fn footer_rect([width, height]: [f32; 2], right: bool) -> [f32; 4] {
    let w = ((width - 12.0) / 2.0).min(150.0);
    let x = (width / 2.0).floor() + if right { 4.0 } else { -w - 4.0 };
    [x, height - 26.0, w, 20.0]
}

fn contains([x, y, w, h]: [f32; 4], [mx, my]: [f32; 2]) -> bool {
    mx >= x && mx < x + w && my >= y && my < y + h
}

fn button(draw: &mut dyn DrawContext, rect: [f32; 4], label: &str, active: bool, focused: bool) {
    let _ = draw.widget_button(rect, &Text::literal(label), active, focused);
}

fn centered(draw: &mut dyn DrawContext, text: &str, x: f32, y: f32, color: u32) {
    draw.text(text, [x - draw.text_width(text) / 2.0, y], color, true);
}
