# uku’s Armor HUD für Horizon

Nativer Rust-Port von uku’s Armor HUD **0.14.0+mc26.3** für Minecraft **26.3**. Das Original stammt von BerdinskiyBear und uku, mit Beiträgen von AnAwesomGuy. Der Port wird unabhängig von den Originalautoren entwickelt. [Originalprojekt](https://github.com/uku3lig/armor-hud)

Die [Paritätsmatrix](docs/PARITAET.md) nennt den Stand pro Funktion. [Tests und Pakete](docs/TESTS.md) dokumentiert die getesteten Builds, Profile und Prüfsummen.

## Bedienung

- Im Spiel `/ukuarmorhud` eingeben. Das Menü enthält die drei Originaltabs **Style**, **Position** und **Warning**.
- Unter **Options → Controls → Key Binds** sind **Toggle Armor Hud** und der Zugang zu den Einstellungen belegbar. Beide sind anfangs unbelegt.
- Die Konfiguration liegt je Horizon-Instanz in `config/ukus_armor_hud.toml`. Die 22 Felder und die Enum-Werte entsprechen der Fabric-Datei `config/ukus-armor-hud.toml`. Für eine Übernahme die Fabric-Datei in die Horizon-Instanz kopieren und mit dem Horizon-Dateinamen speichern.

## Bauen

Benötigt werden Rust, Python 3.11 oder neuer und das Horizon-Werkzeug `cargo-horizon-mod`. Der Mod-Kern hat keine Cargo-Abhängigkeiten. Das Paket bindet beim Installieren die zu seiner Horizon-Revision passende Mod-API ein.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
python3 tools/package.py --validator /pfad/zu/cargo-horizon-mod
```

Das Skript erzeugt `target/horizon-mod/ukus_armor_hud.hmod` und prüft das Archiv mit dem Horizon-Validator. Das Basispaket benötigt Horizon `0b14f8acfd97fa2c750e42795249dcc981178ca4`. Die erweiterte Variante benötigt den [angepassten Horizon-Build](docs/SDK.md) für Vanilla-HUD-Versätze, den Hotbar-Cooldown, die Ausstattung eines beobachteten Mitspielers und effizient gedrehte Slot-Hintergründe.

## Installieren

In einer eigenen Horizon-Instanz für 26.3 das passende Paket in `horizon-native-mods/` installieren und aktivieren. Falls es manuell kopiert wird, gehört `mod.ukus_armor_hud:true` in `horizon-mods.txt` dieser Instanz. Für den lokalen Developer-Build die passende SDK-Basis angeben.

```sh
export HORIZON_LAUNCHER_DEVELOPER_SDK=/pfad/zum/passenden/prebuilt
horizon-launcher native-build --instance Uku-Armor-Rust-Test --version DEVELOPER_VERSION --trust-native-code
horizon-launcher play --instance Uku-Armor-Rust-Test
```

## Architektur und Lizenzen

`src/config.rs` enthält das Konfigurationsschema. `src/hud.rs` berechnet sichtbare Slots, Geometrie, Haltbarkeit und Warnanzeigen. `src/sound.rs` hält den Slotzustand für den Warnton. `src/settings.rs` und `src/horizon.rs` verbinden diese Logik über die native Mod-API mit Spiel und Eingaben. Das Paket enthält Rust-Quellcode und Originalressourcen mit MIT-Hinweis. Vanilla-Texturen und Itemmodelle kommen aus der installierten Spielinstanz. [MIT-Lizenz](LICENSE) · [Ressourcen und Provenienz](docs/ORIGINAL.md)

## Transparenz zum Einsatz künstlicher Intelligenz

Die Entwicklung dieser Rust-Portierung erfolgt unter umfassendem Einsatz künstlicher Intelligenz. Hierfür wird das Modell GPT-6.2 Sol von OpenAI
im Rahmen eines ChatGPT-Plus-Abonnements verwendet.
Die initiale Planung, technische Analyse und Konzeption der Portierung erfolgten mit der Denkstufe „Sehr hoch“ (Extra High). Allein diese Phase beanspruchte etwa 30 % eines vollständigen 5-Stunden-Nutzungskontingents.

Für die anschließende Implementierung, Fehlerbehebung, Testentwicklung und iterative Weiterentwicklung wird GPT-6.2 Sol überwiegend mit der
Denkstufe „Hoch“ (High) eingesetzt. Bis zum aktuellen Entwicklungsstand wurden dabei bereits 2 vollständige 5-Stunden-Nutzungskontingente ausgeschöpft.

Diese Angaben dienen der transparenten Einordnung des KI-Einsatzes und des bisherigen Entwicklungsaufwands. Die Nutzungskontingente entsprechen dabei keiner tatsächlichen Arbeits- oder Rechenzeit.
Die Offenlegung des KI-Einsatzes ist Bestandteil eines transparenten Umgangs mit KI-gestützter Softwareentwicklung. Die Verantwortung für die Veröffentlichung, Qualitätssicherung und Wartung der Portierung verbleibt beim Betreiber dieses Projekts.
