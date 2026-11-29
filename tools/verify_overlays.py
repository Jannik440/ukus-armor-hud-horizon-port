#!/usr/bin/env python3
"""Capture both sides of each vanilla layer-offset option on the modified SDK."""

import argparse
from pathlib import Path

from verify_runtime import Game


def configure(path, source, **settings):
    output = []
    for line in source.splitlines():
        field, sep, _ = line.partition(" = ")
        output.append(f"{field}{sep}{settings[field]}" if field in settings else line)
    path.write_text("\n".join(output) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    game = Game(args.ctl, args.socket, args.output)
    cfg = args.config
    original = cfg.read_text()

    def apply(**values):
        configure(cfg, original, enabled="true", warningShown="false", durabilityDisplay='"BAR"', **values)
        game.wait(30)

    game.call("options-set", "guiScale", 2)
    game.call("options-set", "showSubtitles", "true")
    previous_hand = game.call("options-get", "mainHand")["options"]["mainHand"]["value"]
    game.call("options-set", "mainHand", "right")
    game.equip()
    game.call("command", 'bossbar add ukus_armor_test {"text":"Uku armor test"}')
    game.call("command", "bossbar set ukus_armor_test color red")
    game.call("command", "bossbar set ukus_armor_test value 100")
    game.call("command", "bossbar set ukus_armor_test players @s")
    try:
        for active in ("false", "true"):
            apply(anchor='"TOP_CENTER"', orientation='"HORIZONTAL"', offsetY=4, pushBossbars=active)
            game.screenshot(f"boss-{active}")

        game.call("command", "bossbar remove ukus_armor_test")
        game.call("command", "effect give @s minecraft:speed 120 0 false")
        # Let any recipe notification from the equipment fixture clear.
        game.wait(150)
        for active in ("false", "true"):
            apply(anchor='"TOP"', side='"RIGHT"', orientation='"HORIZONTAL"', offsetX=0, offsetY=4, pushStatusEffectIcons=active)
            game.screenshot(f"effect-{active}")
        game.call("command", "effect clear @s minecraft:speed")

        for active, damage in (("false", 351), ("true", 352)):
            apply(anchor='"BOTTOM"', side='"RIGHT"', orientation='"VERTICAL"', offsetX=0, offsetY=0, pushSubtitles=active)
            game.call("command", f"item replace entity @s armor.head with minecraft:diamond_helmet[minecraft:damage={damage}]")
            game.wait(10)
            game.screenshot(f"subtitle-{active}")
        apply(anchor='"HOTBAR"', side='"RIGHT"', orientation='"HORIZONTAL"', offsetX=0,
              offsetY=0, widgetShown='"ALWAYS"', offhandSlotBehavior='"ADHERE"')
        previous_indicator = game.call("options-get", "attackIndicator")["options"]["attackIndicator"]["value"]
        game.call("options-set", "attackIndicator", 2)
        try:
            game.call("command", "item replace entity @s hotbar.1 with minecraft:netherite_axe")
            game.call("select", 1)
            game.wait(30)
            game.screenshot("attack-before")
            game.call("select", 2)
            game.wait(2)
            game.screenshot("attack-cooldown")
            game.wait(30)
            game.screenshot("attack-ready")
        finally:
            game.call("options-set", "attackIndicator", previous_indicator)
    finally:
        game.call("options-set", "mainHand", previous_hand)
        cfg.write_text(original)
        game.wait(30)


if __name__ == "__main__":
    main()
