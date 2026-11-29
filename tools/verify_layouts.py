#!/usr/bin/env python3
"""Capture style, visibility, and anchor changes in a disposable Horizon world."""

import argparse
from pathlib import Path

from verify_overlays import configure
from verify_runtime import Game


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    game = Game(args.ctl, args.socket, args.output)
    config = args.config
    original = config.read_text()
    default = dict(enabled=True, offsetX=0, offsetY=4, warningShown=False,
                   playBreakSound=False, reversed=False, iconsShown=True, offHandDurability=False,
                   orientation="HORIZONTAL", anchor="TOP_CENTER", style="HOTBAR", side="LEFT",
                   widgetShown="ALWAYS", durabilityDisplay="BAR")

    def capture(name, **changes):
        values = default | changes
        encoded = {
            key: f'"{value}"' if isinstance(value, str) else str(value).lower()
            for key, value in values.items()
        }
        configure(config, original, **encoded)
        game.wait(25)
        game.screenshot(name)

    previous_scale = game.call("options-get", "guiScale")["options"]["guiScale"]["value"]
    game.call("options-set", "guiScale", 2)
    try:
        game.equip()
        for style in ("HOTBAR", "ROUNDED_CORNERS", "ROUNDED", "NONE"):
            capture(f"style-{style.lower()}", style=style)

        for anchor, side in (("TOP_CENTER", "LEFT"), ("TOP", "RIGHT"),
                             ("VERT_CENTER", "LEFT"), ("BOTTOM", "RIGHT"), ("HOTBAR", "LEFT")):
            capture(f"anchor-{anchor.lower()}", anchor=anchor, side=side, orientation="VERTICAL")

        game.call("command", "item replace entity @s armor.chest with minecraft:golden_chestplate")
        game.call("command", "item replace entity @s armor.legs with minecraft:chainmail_leggings")
        capture("forward")
        capture("reversed", reversed=True)
        game.call("command", "item replace entity @s armor.legs with minecraft:air")
        for mode in ("ALWAYS", "IF_ANY_PRESENT", "NOT_EMPTY", "DAMAGED_PIECES"):
            capture(f"visibility-{mode.lower()}", widgetShown=mode)
        capture("no-empty-icons", iconsShown=False)

        for slot in ("head", "chest", "legs", "feet"):
            game.call("command", f"item replace entity @s armor.{slot} with minecraft:air")
        capture("empty-show", widgetShown="ALWAYS")
        capture("empty-hide", widgetShown="IF_ANY_PRESENT")
    finally:
        config.write_text(original)
        game.call("options-set", "guiScale", previous_scale)
        game.wait(25)


if __name__ == "__main__":
    main()
