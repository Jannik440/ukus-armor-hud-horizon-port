                let main_hand_left = host.observed_player_main_hand_left()?;
                (
                    COLLECT.map(|slot| host.observed_player_equipment(slot)),
                    main_hand_left,
                    // RemotePlayer's hotbar selection is not synchronized.
                    0,
                    false,
                )
