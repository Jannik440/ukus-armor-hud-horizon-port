        if layout.vertical {
            draw.sprite_clockwise(
                name,
                [src.x as f32, src.y as f32, src.w as f32, src.h as f32],
                [base.x as f32, base.y.saturating_add(slice.x) as f32, src.h as f32, src.w as f32],
                None,
            );
        }
