# Testprotokoll

## Umgebung

| Komponente | Stand |
|---|---|
| Paketversion | 0.14.0-alpha.1 |
| Minecraft | Java Edition 26.3 |
| Rust | 1.99.1, aarch64-apple-darwin |
| Horizon Launcher | 0.2.78 |
| Basis-Engine und SDK | `0b14f8acfd97fa2c750e42795249dcc981178ca4` |
| Erweiterte Engine und SDK | `6f2031d3485072ce3221aacd40e2df88c4bb676f` |
| Im Launcher installiert, Basis | `native-0b14f8a-b7dfe9c2f50e` |
| Im Launcher installiert, erweitert | `native-6f2031d-b4b114108df6` |
| Mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |
| Fabric-Referenz | 26.3, Loader 0.19.5, Fabric API 0.166.0+26.3, Ukulib 2.2.1+26.3, Mod Menu 21.0.0 |

## Automatisiert

- `cargo fmt --check`, `cargo build --release --locked`, `cargo test --locked` und `cargo clippy --all-targets --locked -- -D warnings` waren erfolgreich. Neun Rust-Tests prüfen Standards, TOML, Filter, Geometrie, Haltbarkeitswerte, Versätze und Warnzustand.
- Der kleine native Probe-Mod wurde im Launcher kompiliert, im Spiel geladen und zeichnete einen Hinweis über die GUI-Schnittstelle. Die tatsächlich paketierten nativen Rust-Quellen durchliefen Clippy mit `-D warnings` gegen das jeweils passende SDK. Horizons Prebuilt-Smoke-Test baute zwei Starter-Mods und den Client aus dem finalen erweiterten SDK.
- Beide HMOD-Dateien wurden mit `cargo-horizon-mod horizon-mod check` validiert. Archivprüfung, Ressourcenprüfung und der Vergleich deterministischer Wiederholungsbuilds waren erfolgreich. Die Mod hat keine externen Laufzeitabhängigkeiten auf Fabric, Java oder Ukulib.

## Laufzeit

- `Uku-Armor-Fabric-Ref`: Spielstart mit der geprüften Original-JAR, erzeugte TOML mit 22 Feldern, geladene Welt, Ausstattung mit festen Schadenswerten, Screenshots für Standard, Zahlen, vertikales HUD und Style-Tab. Der Testtreiber blieb außerhalb der Publikation.
- `Uku-Armor-Rust-Test`: Installation über `native-build`, Spielstart, Clientdaten für Helm, Stiefel, Schwert und Schild. Horizon protokollierte die Wiedergabe von `ukus_armor_hud:armor_breaking`. Das HUD zeigt die Original-Warnpixel und Vanilla-Itemmodelle. Für den Vergleich kamen beide Bilder aus einem 1708 × 960 Pixel großen Fenster bei GUI-Skalierung 2. Hintergrundszene und Textschatten hängen von der Engine ab.
- Der Spieltest des Basispakets öffnete die drei Tabs, löste Reset aus, änderte Anzeige und Layout und schrieb den X-Offset `-7` über das native Texteingabefeld. Das HUD zeigte 3 %, 89 %, 4 % und 4 % mit der Haupthand links. Der Schieberegler speicherte 51 %. Ein ungültiger Offset sperrte **Done**, zeigte einen Tooltip und ließ die TOML unverändert. Vertikales Layout, GUI-Skalierung 3, Wechsel in den Nether und Rückkehr in die Oberwelt wurden ebenfalls geprüft.
- Derselbe Spieltest lief bei 1708 × 960 und 2048 × 1280 Bildpixeln durch. Beide Läufe nutzten GUI-Skalierung 2 und 3.
- `tools/verify_layouts.py` erzeugte 18 Aufnahmen im Basispaket. Die Aufnahmen bestätigen vier Stile, fünf Anker, vier Sichtbarkeitsregeln, leere Slot-Symbole, die umgekehrte Reihenfolge und das Ausblenden bei leerer Ausrüstung.
- Die Screenshot-Paare des finalen erweiterten Pakets messen bei GUI-Skalierung 2 jeweils **+52 Bildpixel** für Bossleiste und Statuseffekt. Die Untertitel rückten bei zwei sichtbaren Slots **34 Bildpixel** und bei vier Slots **114 Bildpixel** nach oben. Das entspricht +26, −17 und −57 GUI-Pixeln. `tools/verify_overlays.py` reproduziert die Aufnahmen.
- Das finale erweiterte Paket verschob die rechte Rüstungsleiste beim Wechsel vom Eisenschwert zur Netherit-Axt um 46 Bildpixel nach rechts und anschließend wieder zurück. Bei GUI-Skalierung 2 entspricht das den 23 GUI-Pixeln des Originals.
- Die finale HMOD lief im Einzelspieler und auf einer separaten Loopback-LAN-Testinstanz auf `127.0.0.1`. Der Host lief ohne Armor HUD. Der Gast zeigte die serverseitig angelegte Diamanthaube mit Resthaltbarkeit 13 und den Schild mit Resthaltbarkeit 16. `tools/verify_observer.py` bestätigte außerdem die Handanzeigen des beobachteten Hosts bei leeren Händen des Gasts. Der Screenshot zeigt **16** am Schild und **10** am Schwert des Hosts. Eine weitere Schadensänderung am Helm des Hosts löste am beobachtenden Client den Warnton aus.
- Nach dem Neustart des finalen Basispakets hatte die TOML denselben SHA-256. Das Menü zeigte **Rounded** und **Numeric**, die Datei weiterhin `offsetX = -7`, `VERTICAL` und 51 %. Das erneute Öffnen derselben gespeicherten 26.3-Welt endete auf diesem Host mit `End of stream`. Eine gespeicherte Welt im modfreien Kontrollprofil zeigte denselben Abbruch. Eine neue Welt ließ sich nach dem Neustart laden.
- J öffnete das Menü, K schaltete das HUD aus und wieder ein und F1 blendete es mit dem Vanilla-HUD aus. Der Bildausschnitt mit der Diamanthaube enthielt 108, 0, 108 und 0 passende Farbpixel. Die Tasten waren im Testprofil belegt und sind bei einer frischen Installation unbelegt.
- Der Warnton spielte nach verändertem Ausrüstungsschaden auch bei ausgeschaltetem Warnsymbol. Bei unverändertem Schaden wiederholte er sich nicht. Mit ausgeschaltetem Warnton blieb der Ereigniszähler nach einer weiteren Schadensänderung gleich.
- `tools/verify_runtime.py` wiederholt den Spieltest in einer geöffneten Kreativ-Testwelt. Der Test benötigt einen aktiven, nur für die Testinstanz gesetzten `--control`-Socket, Cheats und eine vorbereitete Instanz. Er ändert Ausrüstung, Einstellungen und Dimension im Testspiel und legt Bilder im angegebenen Ausgabeordner ab.

```sh
python3 tools/verify_runtime.py \
  --ctl /pfad/zu/horizon-ctl --socket /pfad/zum/test.sock \
  --config /pfad/zur/testinstanz/config/ukus_armor_hud.toml \
  --output /tmp/uku-armor-testbilder
```

## Pakete

| Variante | Dateipfad im Projekt | SHA-256 |
|---|---|---|
| Basis | `target/horizon-mod/ukus_armor_hud.hmod` | `eec57a824fe98da0d9ebe5480f18ca80343db90eff7b94d227394d2ca938e938` |
| Erweitert | `target/horizon-mod/client-hud/ukus_armor_hud.hmod` | `e8b13f0131f0a15ca54e7613f043cc0cc8dac6f29a8f00f960029b9919c700f8` |

Die Original-JAR behielt ihre SHA-256-Prüfsumme. Alle 38 Datei-Einträge des entpackten Referenzordners stimmen byteweise mit der JAR überein. Der Port lud ausschließlich die neu angelegten Testprofile. Die zuletzt geänderte Datei unter `BKSchlecht` datierte bei der Prüfung vor dem ersten Arbeitsauftrag.

## Grenzen des Tests

- **Beobachtete Mitspieler im Basispaket.** Horizons `ClientHost::camera_entity` liefert den Kamera-Handle. Die Ausrüstungsabfrage in `native_living_read_target` akzeptiert clientseitig ausschließlich den lokalen Spieler. Die erweiterte Variante behebt das mit dem lesenden Zugriff auf die synchronisierten Ausrüstungspakete der beobachteten Entität.
- **Item-Pop-Animation.** Das Original ruft `Hud.extractSlot` mit dem Minecraft-Stack und dessen Animationszustand auf. Die 26.3-Methode skaliert das Modell, sobald `getPopTime() - partialTick` positiv ist. Der Client-Paketpfad setzt den Timer für Hotbar-Slots und `ItemStack.copy()` übernimmt ihn bei einer Kopie. Horizons aktives `horizon_items::ItemStack` hat kein entsprechendes Feld. Die Engine verfolgt mit `hotbar_pop` eigene Timer für Hotbar und Nebenhand. Ein zusätzlicher SDK-Getter allein kann für die vier Rüstungsslots keinen äquivalenten Wert liefern. Eine Umsetzung erfordert die Nachverfolgung der Animation beim Inventartransfer sowie eine passende Mod-Zeichenroutine.
- **Bedrockify.** Die optionale Originalintegration liest Safe Area und HUD-Deckkraft aus Bedrockify. Die vorhandene Mod ist eine Fabric-Erweiterung. Für den nativen 26.3-Client war kein Bedrockify-Anbieter und keine entsprechende gemeinsame Konfigurationsschnittstelle vorhanden. Das Layout arbeitet daher mit dem normalen Horizon-Bildschirmbereich.
- **Performance.** Vier Läufe à 4 Sekunden wechselten in derselben Szene des Basispakets zwischen ausgeblendetem und sichtbarem HUD. Bei rund 30 FPS im Hintergrund lag das CPU-Frame-P50 bei 1,83–1,85 ms ohne HUD und 1,67–1,89 ms mit HUD. Das GPU-Frame-P50 lag bei 6,05–6,06 ms ohne HUD und 6,08–6,09 ms mit HUD. Die kurze Messung eignet sich als Prüfung auf grobe Einbrüche in dieser Szene.
