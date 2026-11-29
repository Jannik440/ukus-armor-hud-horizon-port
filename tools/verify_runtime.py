#!/usr/bin/env python3
"""Exercise the equipped HUD and all three tabs in a disposable Horizon world."""

import argparse
import json
from pathlib import Path
import subprocess
import tomllib

DEFAULT_GEAR = (
    ("armor.head", "diamond_helmet", 350),
    ("armor.feet", "iron_boots", 20),
    ("weapon.offhand", "shield", 320),
    ("weapon.mainhand", "iron_sword", 240),
)


class Game:
    def __init__(self, ctl, socket, output):
        self.prefix = [ctl, "--socket", str(socket)]
        self.output = output

    def call(self, *args):
        process = subprocess.run(
            [*self.prefix, *map(str, args)],
            text=True, capture_output=True, timeout=60,
        )
        result = json.loads(process.stdout)
        if "error" in result:
            raise RuntimeError(result["error"])
        process.check_returncode()
        return result

    def wait(self, ticks=10):
        self.call("wait", ticks)

    def screenshot(self, name):
        result = self.call("screenshot", self.output / f"{name}.png")
        print(f'{name} {result["width"]}x{result["height"]}', flush=True)

    def settings(self):
        self.call("command", "ukuarmorhud")
        self.wait()
        assert self.call("screen")["screen"] == "mod"

    def button(self, label):
        self.call("click-button", label)

    def viewport(self):
        w, h = self.call("status")["renderer"]["size"]
        scale = self.call("options-get", "guiScale")["options"]["guiScale"]["value"]
        return ((w + scale - 1) // scale, (h + scale - 1) // scale)

    def equip(self):
        self.call("select", 1)
        for slot, item, damage in DEFAULT_GEAR:
            response = self.call(
                "command", f"item replace entity @s {slot} with minecraft:{item}[minecraft:damage={damage}]"
            )
            assert any("Replaced" in line for line in response["chat"]), (slot, response)
        self.wait(20)
        inventory = self.call("inventory")
        assert [inventory["armor"][i]["durability_left"] for i in (0, 3)] == [13, 175]
        assert inventory["offhand"]["durability_left"] == 16
        assert inventory["hotbar"][0]["durability_left"] == 10

    def test(self, config):
        assert self.call("state")["screen"] == "playing", "Open the disposable test world first."
        self.call("options-set", "guiScale", 2)
        self.call("options-set", "showSubtitles", "true")
        self.settings()
        self.button("Reset To Default")
        self.wait()
        assert tomllib.loads(config.read_text())["durabilityDisplay"] == "BAR"
        # Exercise a changed damage value so the test can also run in an existing fixture.
        self.call("command", "item replace entity @s armor.head with minecraft:air")
        self.wait()
        self.equip()
        status = self.call("status")
        assert status["heard"].get("ukus_armor_hud:armor_breaking", 0) > 0
        self.screenshot("horizontal-default")

        self.settings()
        self.button("Durability Display: Bar")
        self.button("Show Main Hand Durability: OFF")
        self.button("Done")
        self.wait()
        values = tomllib.loads(config.read_text())
        assert values["durabilityDisplay"] == "NUMERIC" and values["mainHandDurability"]
        self.screenshot("horizontal-numeric")

        self.settings()
        self.button("Durability Display: Numeric")
        self.button("Done")
        self.wait()
        assert tomllib.loads(config.read_text())["durabilityDisplay"] == "PERCENTAGE"
        previous_hand = self.call("options-get", "mainHand")["options"]["mainHand"]["value"]
        self.call("options-set", "mainHand", "left")
        try:
            self.wait()
            self.screenshot("horizontal-percentage-left-hand")
        finally:
            self.call("options-set", "mainHand", previous_hand)

        self.settings()
        self.button("Durability Display: Percentage")
        self.button("Durability Display: Bar")
        self.button("Style: Hotbar")
        self.button("Style: Rounded Corners")
        self.button("Show Widget: Not Empty")
        self.button("Show Widget: Damaged Pieces")
        self.screenshot("settings-style")
        self.call("key", "right", "tap")
        self.wait()
        self.button("Anchor: Hotbar")
        self.button("Anchor: Top Center")
        self.button("Orientation: Horizontal")
        self.screenshot("settings-position")
        # Original grid has eight rows on Position and only the final two are text fields.
        w, h = self.viewport()
        first = 24 + max(0, (h - 36 - 24 - (8 * 24 - 4)) // 6)
        self.call("click-at", w // 2, first + 6 * 24 + 8)
        self.call("key", "backspace", "tap")
        self.call("type", "-7")
        self.call("key", "enter", "tap")
        self.call("key", "right", "tap")
        self.wait()
        self.screenshot("settings-warning")
        self.button("Show Warning: ON")
        self.button("Show Warning: OFF")
        warning_top = 24 + max(0, (h - 36 - 24 - (5 * 24 - 4)) // 6)
        self.call("click-at", w // 2, warning_top + 4 * 24 + 8)
        self.call("key", "right", "tap")
        self.button("Done")
        self.wait()
        values = tomllib.loads(config.read_text())
        assert (values["style"], values["widgetShown"], values["anchor"], values["orientation"]) == (
            "ROUNDED", "ALWAYS", "TOP", "VERTICAL"
        )
        assert values["offsetX"] == -7, values
        assert abs(values["minDurabilityPercentage"] - 0.51) < 0.0001, values
        self.screenshot("vertical-numeric")

        original = config.read_bytes()
        self.settings()
        self.call("key", "right", "tap")
        self.wait()
        self.call("click-at", w // 2, first + 7 * 24 + 8)
        self.call("key", "backspace", "tap")
        self.call("type", "-")
        self.call("click-at", w // 2 + 50, h - 16)
        assert self.call("screen")["screen"] == "mod"
        self.screenshot("invalid-offset-tooltip")
        self.call("key", "escape", "tap")
        self.wait()
        assert self.call("screen")["screen"] == "playing"
        assert config.read_bytes() == original

        self.call("options-set", "guiScale", 3)
        self.wait()
        self.screenshot("vertical-scale-three")

        self.call("command", "execute in minecraft:the_nether run tp @s 0 100 0")
        self.call("wait-ready")
        assert self.call("status")["dimension"] == "minecraft:the_nether"
        self.screenshot("nether")
        self.call("command", "execute in minecraft:overworld run tp @s 0 100 0")
        self.call("wait-ready")
        assert self.call("status")["dimension"] == "minecraft:overworld"
        self.screenshot("returned")
        print("Runtime checks passed.", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    Game(args.ctl, args.socket, args.output).test(args.config)


if __name__ == "__main__":
    main()
