# Horizon-SDK-Erweiterung

Ausgangsrevision ist `0b14f8acfd97fa2c750e42795249dcc981178ca4` mit Mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Der SDK-Branch für den Port endet bei `86ad8bd7602265965332665b8a949843d6f35b63`. Seine sechs Commits lassen sich aus dem Git-Mail-Patch anwenden. Der Quellbaum hat die Git-ID `c90fbab915f606b883f86c820c9e6c87a92b2a93`. Horizon lizenziert den geänderten Code unter LGPL-3.0. [Patch](../sdk/client-hud.patch) · [Lizenz](../sdk/LICENSE)

Das Basispaket nutzt ganzzahlige GUI-Pixel, die geladenen Vanilla-Sprites und die normale Engine-Routine zum Zeichnen von ItemStacks. `GuiLayerPreEvent` des Basis-SDKs lässt eine Vanilla-Ebene blockieren, stellt ihre Geometrie aber nicht zur Verschiebung bereit. Die Erweiterung nimmt den Y-Versatz nur für den Pre-Hook der aktuellen Ebene an. Der Host verschiebt ausschließlich die anschließend von der Vanilla-Ebene hinzugefügten Vertices. Eine weitere Zeichenmethode dreht einen Ausschnitt aus der aktiven GUI-Atlastextur im Uhrzeigersinn. Dadurch kann eine vertikale Leiste mit wenigen Quads gezeichnet werden.

Der zweite Commit öffnet `PlayerRef::attack_strength_scale` für den lokalen Client. Das Basis-SDK sucht hier nur in der serverseitigen Spielerliste und kann auf dem Client keinen Cooldown liefern. Der Patch verwendet `player_read_both` und auf der Clientseite denselben Hand-Timer wie die Hotbar. Die Serverberechnung bleibt erhalten.

Der dritte Commit gibt dem Client-SDK lesenden Zugriff auf Ausrüstung und Händigkeit eines beobachteten Spielers. Die Daten stammen aus den normalen Ausrüstungs- und Entitätspaketen und sind nur für den aktuellen Kameraspieler erreichbar. Der Port liest die Handanzeige, Warntöne und Overlay-Geometrie aus dieser Perspektive. Der ausgewählte Slot eines entfernten Spielers wird nicht synchronisiert. Wie der Fabric-`RemotePlayer` verwendet der Port in diesem Fall Slot 0.

Der vierte Commit hält den vorübergehenden Aufnahmetimer direkt am Stack. Damit übernimmt Rüstung den Timer beim Anlegen aus der Hotbar, wie im Original. Der Timer zählt pro Inventartick ab und bleibt außerhalb von NBT, Paketdaten und Stack-Vergleichen. Der Port verwendet die Geometrie von `Hud.extractSlot` auch für das Itemmodell der Rüstung. Haltbarkeitsbalken und Mengendekoration bleiben an ihrer normalen Position.

Der fünfte Commit gibt dem Einstellungsmenü Zugang zu den vorhandenen Widget-Tooltip-Positionern und zum System-Toast `NARRATOR_TOGGLE`, den auch Ukulib für Reset verwendet. Maus und Tastatur nutzen die Positionierung des jeweiligen Vanilla-Eingabetyps.

Der sechste Commit verbindet **Mods → Config** mit der eigenen Einstellungsseite eines nativen Pakets. Das Paket setzt dazu unter `[properties]` den Wert `"horizon:config-screen" = true`. Horizon öffnet die Seite erst, wenn der Client vollständig bereit und die Mod aktiv ist. Nach **Done**, **Reset To Default** oder Escape kehrt der Client zum ausgewählten Mod-Eintrag zurück. Die normalen von Horizon erzeugten Einstellungsseiten bleiben für andere Mods verfügbar. Der Port verwendet seinen bestehenden Rust-Screen auch für diesen Einstieg.

```sh
git switch -c uku/client-hud 0b14f8acfd97fa2c750e42795249dcc981178ca4
git am --committer-date-is-author-date /pfad/zum/port/sdk/client-hud.patch
git rev-parse 'HEAD^{tree}'
python3 tools/prebuilt_game.py build /pfad/zum/hud-prebuilt
cargo build --locked --profile fast -p horizon-game --bin horizon-client
cargo build --locked --profile fast -p horizon-client-lib --bin horizon-ctl
cargo build --locked --profile fast -p horizon-prepare -p horizon-server
cargo run --locked -p cargo-horizon-mod -- wasm-std "$PWD/target/fast/horizon-wasm-std.wasm"
target/fast/horizon-prepare compile-exporters --root "$PWD"
```

Die Developer-Installation benötigt die vier Programme und die WASM-Standardbibliothek im selben Buildordner. Der Exporter-Schritt setzt eine vorbereitete 26.3-Installation und JDK 25 voraus. Aus dem ausgegebenen Ordner werden `server/`, `client/` und `manifest.json` nach `exporters/` im Horizon-Checkout kopiert. Die Exporter und Companion-Programme ändern sich mit diesem Patch nicht.

```sh
horizon-launcher developer-install /pfad/zum/horizon-checkout \
  --program /pfad/zum/horizon-checkout/target/fast/horizon-client --trust-unsigned
horizon-launcher prepare --version DEVELOPER_VERSION
python3 /pfad/zum/port/tools/package.py --validator /pfad/zu/cargo-horizon-mod \
  --sdk-commit "$(git -C /pfad/zum/horizon-checkout rev-parse HEAD)"
```

Beim Anwenden des Patches kann die Git-Commit-ID abhängig von den Committer-Metadaten abweichen. Das Paketierungsskript verwendet deshalb die eigene Commit-ID aus `git rev-parse HEAD`. Die erweiterte HMOD liegt unter `target/horizon-mod/client-hud/ukus_armor_hud.hmod` und verlangt genau das SDK, mit dem sie paketiert wurde. `HORIZON_LAUNCHER_DEVELOPER_SDK` zeigt beim Installieren auf dessen Prebuilt-Verzeichnis. [Getestete Stände](TESTS.md)
