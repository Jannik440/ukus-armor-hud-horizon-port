#!/usr/bin/env python3
"""Capture the settings reset toast and the keyboard and mouse tooltips."""

import argparse
from pathlib import Path
import tomllib

from PIL import Image

from verify_runtime import Game


def toast_pixels(path):
    with Image.open(path) as image:
        width = image.width
        panel = image.convert("RGB").crop((width - 328, 0, width, 68))
        return sum(count for count, (r, g, b) in panel.getcolors(panel.width * panel.height)
                   if r > 180 and g > 180 and b < 70)


def tooltip_pixels(path, y, side):
    with Image.open(path) as image:
        middle = image.width // 2
        left, right = (middle - 240, middle) if side == "left" else (middle, middle + 240)
        panel = image.convert("RGB").crop((left, y - 12, right, y + 70))
        return sum(count for count, (r, g, b) in panel.getcolors(panel.width * panel.height)
                   if g < 30 and 15 < r < 100 and b > g + 20 and r > g + 15)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", required=True, type=Path)
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    game = Game(args.ctl, args.socket, args.output)

    game.call("options-set", "guiScale", 2)
    game.wait(20)
    game.screenshot("before-reset")
    game.settings()
    game.button("Reset To Default")
    game.wait(14)
    assert game.call("screen")["screen"] == "playing"
    config = tomllib.loads(args.config.read_text())
    assert config["offsetX"] == 0 and config["durabilityDisplay"] == "BAR"
    game.screenshot("reset-toast")
    assert toast_pixels(args.output / "reset-toast.png") > 30 + toast_pixels(
        args.output / "before-reset.png"
    )
    game.wait(110)

    game.settings()
    game.call("key", "right", "tap")
    game.call("click-at", 20, 60)
    game.wait()
    game.screenshot("before-tooltip")
    for _ in range(7):
        game.call("key", "tab", "tap")
    game.wait()
    game.screenshot("keyboard-tooltip")
    width, height = game.viewport()
    first = 24 + max(0, (height - 36 - 24 - (8 * 24 - 4)) // 6)
    game.call("click-at", width // 2, first + 6 * 24 + 8)
    game.wait()
    game.screenshot("pointer-tooltip")
    before = args.output / "before-tooltip.png"
    y = (first + 6 * 24 + 8) * 2
    for name, side in (("keyboard-tooltip", "left"), ("pointer-tooltip", "right")):
        assert tooltip_pixels(args.output / f"{name}.png", y, side) > 100 + tooltip_pixels(
            before, y, side
        ), f"{name} did not display the tooltip on the expected side"
    game.call("key", "escape", "tap")
    game.wait()


if __name__ == "__main__":
    main()
