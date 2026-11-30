#!/usr/bin/env python3
"""Pack and validate the native mod for Horizon."""

import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SOURCES = ("config.rs", "hud.rs", "sound.rs")
ASSETS = (
    "icon.png",
    "lang/en_us.json",
    "sounds.json",
    "sounds/armor_breaking.ogg",
    "textures/gui/sprites/armor_warning.png",
)
SOURCE_DATE = (1980, 1, 1, 0, 0, 0)


def replace_once(source, marker, replacement):
    if source.count(marker) != 1:
        raise ValueError(f"Expected exactly one SDK insertion point for {marker!r}")
    return source.replace(marker, replacement, 1)


def build_portable_base(validator, members, mod_id, destination):
    # Stage only the shipped Rust sources and resources so Horizon's scanner
    # sees the same project that the launcher will compile.
    with TemporaryDirectory(prefix="uku-horizon-release-") as staging:
        project = Path(staging)
        for name, data in members.items():
            source = project / name
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(data)
        subprocess.run([validator, "horizon-mod", "build"], cwd=project, check=True)
        built = project / "target" / "horizon-mod" / f"{mod_id}.hmod"
        with zipfile.ZipFile(built) as archive:
            names = set(archive.namelist())
            if "uses.json" not in names:
                raise ValueError("Horizon did not generate uses.json for the base mod")
            for name, data in members.items():
                if name not in names or archive.read(name) != data:
                    raise ValueError(f"Horizon changed or omitted {name}")
        shutil.copyfile(built, destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--validator", default=shutil.which("cargo-horizon-mod"))
    variant = parser.add_mutually_exclusive_group()
    variant.add_argument("--sdk-commit", help="Use the SDK extensions from sdk/")
    variant.add_argument(
        "--portable-base", action="store_true",
        help="Build the base package with Horizon's API compatibility table (requires its signed SDK)",
    )
    args = parser.parse_args()
    validator = shutil.which(args.validator) if args.validator else None
    if not validator:
        parser.error("Pass --validator PATH to Horizon's cargo-horizon-mod executable.")
    validator = str(Path(validator).resolve())

    manifest = (ROOT / "horizon-mod.toml").read_text()
    meta = tomllib.loads(manifest)
    if args.sdk_commit:
        if len(args.sdk_commit) != 40 or any(c not in "0123456789abcdef" for c in args.sdk_commit):
            parser.error("--sdk-commit must be a full lowercase Git commit hash.")
        manifest = manifest.replace(meta["native"]["horizon"], args.sdk_commit)
        manifest += '\n[properties]\n"horizon:config-screen" = true\n'
    manifest_cargo = (ROOT / "Cargo.toml").read_text().rstrip() + (
        '\n\n[dependencies]\n'
        'horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }\n'
    )
    entry = (ROOT / "src/horizon.rs").read_text()
    settings = (ROOT / "src/settings.rs").read_text()
    if args.sdk_commit:
        entry = replace_once(entry, "const CAN_SHIFT: bool = false;", "const CAN_SHIFT: bool = true;")
        entry = replace_once(entry, "    // SDK_LAYER_SHIFT", (ROOT / "sdk/client-hud-hook.rs.inc").read_text().rstrip())
        entry = replace_once(
            entry,
            "                // SDK_OBSERVED_PLAYER\n                return None;",
            (ROOT / "sdk/observed-player.rs.inc").read_text().rstrip(),
        )
        entry = replace_once(
            entry,
            "                    // SDK_ITEM_POP\n                    draw.gui_draw_item_with(stack, at, None);",
            "                    let pop = _host.camera_equipment_pop(COLLECT[index]);\n"
            "                    draw.gui_draw_item_pop(stack, at, pop);",
        )
        entry = replace_once(
            entry,
            "        // SDK_RESET_NOTIFICATION\n"
            "        self.state.lock().unwrap().notice = Some((\n"
            "            Instant::now() + Duration::from_secs(3),\n"
            '            "Sucessfully reset config!",\n'
            "        ));",
            "        let _ = _host.update_narrator_toast(\n"
            '            mod_api::Text::literal("Sucessfully reset config!"), None,\n'
            "        );",
        )
        settings = replace_once(
            settings,
            "                    // SDK_WIDGET_TOOLTIP\n"
            "                    if contains(tooltip.rect, mouse) {\n"
            "                        let _ = draw.gui_tooltip(&tooltip.lines, mouse);\n"
            "                    }",
            "                    let _ = draw.gui_widget_tooltip(\n"
            "                        &tooltip.lines, tooltip.rect, mouse,\n"
            "                        self.focus == Some(tooltip.widget),\n"
            "                    );",
        )
        start = entry.index("        // SDK_VERTICAL_START")
        end = entry.index(" else {", entry.index("        // SDK_VERTICAL_END", start))
        rotated = (ROOT / "sdk/vertical-sprite.rs.inc").read_text().rstrip()
        entry = entry[:start] + rotated + entry[end:]
    members = {
        "horizon-mod.toml": manifest.encode(),
        "Cargo.toml": manifest_cargo.encode(),
        "Cargo.lock": (ROOT / "Cargo.lock").read_bytes(),
        "LICENSE": (ROOT / "LICENSE").read_bytes(),
        "src/lib.rs": entry.encode(),
        **{f"src/{name}": (ROOT / "src" / name).read_bytes() for name in SOURCES},
        "src/settings.rs": settings.encode(),
    }
    if (ROOT / "README.md").is_file():
        members["README.md"] = (ROOT / "README.md").read_bytes()
    for name in ASSETS:
        path = f"assets/ukus_armor_hud/{name}"
        members[path] = (ROOT / path).read_bytes()
    members["icon.png"] = members["assets/ukus_armor_hud/icon.png"]
    directory = ROOT / "target" / "horizon-mod"
    if args.sdk_commit:
        directory = directory / "client-hud"
    elif args.portable_base:
        directory = directory / "portable-base"
    directory.mkdir(parents=True, exist_ok=True)
    package = directory / f'{meta["id"]}.hmod'
    temporary = package.with_name(f'{meta["id"]}.candidate.hmod')
    try:
        if args.portable_base:
            build_portable_base(validator, members, meta["id"], temporary)
        else:
            with zipfile.ZipFile(temporary, "w") as archive:
                for name, data in sorted(members.items()):
                    info = zipfile.ZipInfo(name, SOURCE_DATE)
                    info.create_system = 3
                    info.external_attr = 0o100644 << 16
                    archive.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        subprocess.run([validator, "horizon-mod", "check", str(temporary), "--json"], cwd=ROOT, check=True)
        temporary.replace(package)
    finally:
        temporary.unlink(missing_ok=True)
    print(f"{hashlib.sha256(package.read_bytes()).hexdigest()}  {package}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError, zipfile.BadZipFile) as error:
        raise SystemExit(str(error)) from None
