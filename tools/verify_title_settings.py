#!/usr/bin/env python3
"""Exercise custom settings from Horizon's Mods list before opening a world."""

import argparse
from pathlib import Path
import time
import tomllib

from verify_runtime import Game


def widget(game, label, timeout=10):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        for item in game.call("ui")["widgets"]:
            if item.get("label") == label and item["enabled"]:
                return item
        time.sleep(0.15)
    raise AssertionError(f"Missing enabled widget {label!r}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", required=True, type=Path)
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    game = Game(args.ctl, args.socket, args.output)

    assert game.call("state")["world"] is None
    options = widget(game, "Options...")
    game.button("Mods")
    widget(game, "Open Mods Folder")
    search = next(item for item in game.call("ui")["widgets"] if item["kind"] == "field")
    x, y, w, h = search["bounds"]
    # The disposable profile lists Horizon and Minecraft before uku's Armor HUD.
    game.call("click-at", round(x + w / 2), round(y + h + 6 + 2 + 2 * 28 + 14))
    widget(game, "Config")
    game.screenshot("mods-config")
    game.button("Config")
    widget(game, "Reset To Default")
    game.screenshot("title-settings")

    before = tomllib.loads(args.config.read_text())["mainHandDurability"]
    game.button(f"Show Main Hand Durability: {'ON' if before else 'OFF'}")
    game.button("Done")
    widget(game, "Config")
    assert tomllib.loads(args.config.read_text())["mainHandDurability"] != before

    game.button("Config")
    widget(game, "Reset To Default")
    game.button("Reset To Default")
    widget(game, "Config")
    assert tomllib.loads(args.config.read_text())["mainHandDurability"] is False
    game.screenshot("title-reset")
    game.button("Back")
    widget(game, options["label"])
    assert game.call("state")["world"] is None
    print("Title settings saved, reset, and returned to the selected Mods entry.")


if __name__ == "__main__":
    main()
