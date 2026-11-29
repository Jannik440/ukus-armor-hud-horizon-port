    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut mod_api::GuiLayerPreEvent<'_>) -> Flow {
        if !host.on(ID) || !matches!(event.layer, "minecraft:boss_overlay" | "minecraft:effects" | "minecraft:subtitle_overlay") {
            return Flow::Continue;
        }
        let mut state = self.state.lock().unwrap();
        if state.config.enabled
            && let Some(snapshot) = state.snapshot(host)
            && let Some(layout) = Layout::new(&state.config, &snapshot.player, size(event.draw), 0)
        {
            let shifts = layout.pushes(&state.config);
            let shift = match event.layer {
                "minecraft:boss_overlay" => shifts.boss,
                "minecraft:effects" => shifts.effects,
                "minecraft:subtitle_overlay" => -shifts.subtitles,
                _ => unreachable!(),
            };
            if shift != 0 {
                event.draw.shift_vanilla_layer_y(shift);
            }
        }
        Flow::Continue
    }
