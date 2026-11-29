#!/usr/bin/env python3
"""Equip a newly received helmet and compare its moving and resting HUD model."""

import argparse
from pathlib import Path
import shlex
import subprocess

from PIL import Image

from verify_overlays import configure
from verify_runtime import Game


def helmet_extent(path, region):
    with Image.open(path) as image:
        crop = image.convert("RGB").crop(region)
        pixels = crop.load()
        points = [
            (x, y)
            for y in range(crop.height)
            for x in range(crop.width)
            if (color := pixels[x, y])[1] > 115 and color[2] > 100
            and min(color[1], color[2]) > color[0] * 1.6
        ]
    if not points:
        return (0, 0)
    xs, ys = zip(*points)
    return (max(xs) - min(xs) + 1, max(ys) - min(ys) + 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", required=True, type=Path)
    parser.add_argument("--host-socket", type=Path,
                        help="Have the local LAN host send the test helmet to the client.")
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)

    game = Game(args.ctl, args.socket, args.output)
    host = Game(args.ctl, args.host_socket, args.output) if args.host_socket else None
    target = game.call("status")["server"]["name"] if host else "@s"
    give = f"item replace entity {target} hotbar.0 with minecraft:diamond_helmet[minecraft:damage=350]"
    config = args.config
    original = config.read_text()
    initial_mode = game.call("state")["gamemode"]
    scale = game.call("options-get", "guiScale")["options"]["guiScale"]["value"]
    game.call("options-set", "guiScale", 2)
    try:
        game.call("command", "gamemode survival")
        game.call("command", "item replace entity @s weapon.offhand with minecraft:air")
        for slot in ("chest", "legs", "feet"):
            game.call("command", f"item replace entity @s armor.{slot} with minecraft:air")
        game.call("select", 1)
        game.call("look", 0, -55)
        configure(config, original, enabled="true", anchor='"HOTBAR"', side='"LEFT"',
                  offsetX=0, offsetY=0, style='"HOTBAR"', orientation='"HORIZONTAL"',
                  widgetShown='"NOT_EMPTY"', offhandSlotBehavior='"ALWAYS_IGNORE"',
                  warningShown="false", playBreakSound="false", durabilityDisplay='"BAR"')
        game.wait(25)
        width, height = game.viewport()
        x, y = (width // 2 - 98 - 22) * 2, (height - 22) * 2
        region = (x, y - 8, x + 44, y + 44)
        measurements = []
        for attempt, delay in enumerate((1, 0, 2, 3), start=1):
            game.call("command", "item replace entity @s armor.head with minecraft:air")
            game.call("command", "item replace entity @s hotbar.0 with minecraft:air")
            game.wait(8)
            moving = args.output / f"pop-moving-{attempt}.png"
            steady = args.output / f"pop-steady-{attempt}.png"
            if host:
                host.call("command", give)
                for _ in range(20):
                    helmet = game.call("inventory")["hotbar"][0]
                    if helmet and helmet.get("durability_left") == 13:
                        break
                else:
                    raise AssertionError("Client did not receive the helmet in the selected slot")
            commands = [
                *([] if host else [shlex.join(["command", give])]),
                *([f"wait {delay}"] if delay and not host else []),
                "use-item",
                shlex.join(["screenshot", str(moving)]),
                "wait 10",
                shlex.join(["screenshot", str(steady)]),
            ]
            subprocess.run(
                [*game.prefix, "script"],
                input="\n".join(commands) + "\n", text=True, check=True, timeout=60,
            )
            armor = game.call("inventory")["armor"][0]
            if not armor or armor.get("durability_left") != 13:
                continue
            a, b = helmet_extent(moving, region), helmet_extent(steady, region)
            measurements.append((a, b))
            if 0 < a[0] < b[0] and a[1] > b[1] > 0:
                print(f"Equipped helmet: moving {a[0]}x{a[1]}, steady {b[0]}x{b[1]}")
                return
        assert any(a[0] and b[0] for a, b in measurements), (
            f"No visible equipped helmet pair in the expected HUD slot: {measurements}"
        )
        raise AssertionError(f"No moving equipped model measured: {measurements}")
    finally:
        config.write_text(original)
        game.call("options-set", "guiScale", scale)
        game.call("command", f"gamemode {initial_mode}")
        game.wait(25)


if __name__ == "__main__":
    main()
