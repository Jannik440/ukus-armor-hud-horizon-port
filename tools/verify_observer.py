#!/usr/bin/env python3
"""Check hand durability while spectating a player on a disposable LAN server."""

import argparse
from pathlib import Path

from verify_runtime import Game

BREAK_SOUND = "ukus_armor_hud:armor_breaking"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ctl", required=True)
    parser.add_argument("--socket", type=Path, required=True, help="The modded LAN guest.")
    parser.add_argument("--host-socket", type=Path, required=True, help="The unmodded LAN host.")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    client = Game(args.ctl, args.socket, args.output)
    host = Game(args.ctl, args.host_socket, args.output)
    lan = host.call("lan", "status")
    assert lan["open"]
    assert client.call("status")["server"]["address"].endswith(f":{lan['port']}")

    client.settings()
    client.button("Reset To Default")
    client.wait()
    client.settings()
    client.button("Durability Display: Bar")
    client.button("Show Main Hand Durability: OFF")
    client.button("Done")
    client.wait()

    host.call("select", 1)
    host.call("command", "item replace entity @s weapon.mainhand with minecraft:iron_sword[minecraft:damage=240]")
    host.call("command", "item replace entity @s weapon.offhand with minecraft:shield[minecraft:damage=320]")
    host.call("command", "item replace entity @s armor.head with minecraft:diamond_helmet")
    client.call("command", "item replace entity @s weapon.mainhand with minecraft:air")
    client.call("command", "item replace entity @s weapon.offhand with minecraft:air")
    client.call("command", "gamemode spectator")
    client.wait(20)
    assert client.call("state")["gamemode"] == "spectator"
    client.screenshot("spectator-self")
    try:
        client.call("command", f"spectate {lan['host']}")
        client.wait(20)
        joined = client.call("status")
        assert any("Now spectating" in line for line in joined["server"]["chat"])
        assert any(
            entry["main_hand"] == "minecraft:iron_sword" and entry["off_hand"] == "minecraft:shield"
            for entry in joined["server"]["player_equipment"]
        )
        client.screenshot("spectator-player")
        heard = joined["heard"].get(BREAK_SOUND, 0)
        host.call("command", "item replace entity @s armor.head with minecraft:diamond_helmet[minecraft:damage=351]")
        client.wait(20)
        assert client.call("status")["heard"].get(BREAK_SOUND, 0) > heard
        print("Observed equipment and warning sound checks passed.", flush=True)
    finally:
        client.call("command", "spectate")
        client.call("command", "gamemode creative")
        client.wait()


if __name__ == "__main__":
    main()
