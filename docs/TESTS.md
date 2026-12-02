# Testprotokoll

## Release 0.14.0

| Merkmal | Getesteter Stand |
|---|---|
| Minecraft | Java Edition 26.3 |
| Plattform | macOS ARM64 |
| Horizon-Nightly | `nightly-2026-11-22-f1bb66f` |
| Signiertes SDK | `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` |
| Mixins-Revision | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |
| Launcher für den nativen Build | 0.2.108 |
| Launcher für den Spielstart | 0.2.78 |
| Installierter Spielbuild | `native-f1bb66f-4870483fd504` |
| SHA-256 der HMOD | `fce89f90296d61ffc52b0b069631f644cb4168f0da917e3cb1449b7b06eb9361` |

Die vom Horizon-Team bereitgestellten Launcher- und Spielarchive stimmten mit Horizon-signierten Prüfsummen überein. Der reguläre Launcher baute die endgültige `.hmod` in einem neuen Profil mit dem signierten SDK vom Spiegel. Der separat entpackte Launcher 0.2.108 erhielt beim Spielstart keine Antwort vom macOS-Schlüsselbund. Der bereits angemeldete offizielle Launcher 0.2.78 startete denselben Build. Im Spiel wurden vier Ausrüstungswerte, der Warnton, die Sichtbarkeit des HUD, GUI-Skalierung 2 und 3 das Öffnen und Speichern der Einstellungen sowie der Wechsel zwischen Oberwelt und Nether geprüft. Der Test verwendete Mausklicks an den Widgetpositionen, da der Steuersocket-Befehl `screen` beim geöffneten Mod-Menü im ersten Durchlauf auslief. [Installationsanleitung](../README.md#installieren) · [Horizon-Bundle](https://discord.com/channels/1559227979002028052/1559227979559731353/1574871091330023498)

Der Release enthält die Basisvariante für das unveränderte Spiel. Die in der Paritätsmatrix beschriebenen SDK-Erweiterungen gehören zum Developer-Build der Vorabversion. [Paritätsmatrix](PARITAET.md)

## Hintergrund zur Release-Vorbereitung

Am 30. November 2026 scheiterte die Installation der veröffentlichten Alpha.3-Basisdatei in einer frischen Instanz auf `nightly-2026-11-18-0b14f8a`. Horizons Launcher meldete fehlende Mod-Werkzeuge. Das passende signierte SDK war über GitHub und über den geprüften Horizon-Spiegel jeweils per HTTP 404 unerreichbar. Die bisherigen Spieltests verwendeten die lokalen Developer-SDKs. [Horizon-SDK und Signaturprüfung](https://arismoko.github.io/horizon/how-to/native-mods/04-what-the-launcher-does.html)

Der reguläre Veröffentlichungskandidat verwendet das Basispaket. Sobald für eine verwendbare offizielle Minecraft-26.3-Nightly ein signiertes SDK verfügbar ist, dessen vollständige Revision und Mixins-Revision in `horizon-mod.toml` hinterlegen. Die Release-Version in `horizon-mod.toml`, `Cargo.toml` und `Cargo.lock` angleichen. Der folgende Befehl baut das Paket mit Horizons API-Kompatibilitätsliste.

```sh
python3 tools/package.py --portable-base --validator /pfad/zu/cargo-horizon-mod
```

Das Skript ruft `cargo horizon-mod build` für die ausgelieferten Quellen auf, prüft `uses.json` und legt die validierte Datei unter `target/horizon-mod/portable-base/ukus_armor_hud.hmod` ab. Horizon kann die Liste mit der Oberfläche einer anderen Nightly vergleichen. Für jede genannte kompatible Nightly bleibt ein Installations- und Spieltest erforderlich.

Vor der Freigabe dieselbe HMOD auf der Zielplattform in einer frischen regulären Horizon-Instanz mit unveränderten Signaturschlüsseln und ohne Developer-SDK installieren. Aus dem Launcher über **Mods → Native Mods → Build** bauen, eine frische Welt öffnen und Ausrüstung, HUD und `/ukuarmorhud` mit dem unten beschriebenen Spieltest prüfen. Die getestete Horizon-Version, Plattform und SHA-256 im Release festhalten und genau diese Datei hochladen. Downloads aus dem privaten Repository setzen Zugriff auf das Repository voraus.

## Umgebung

| Komponente | Stand |
|---|---|
| Paketversion | 0.14.0-alpha.3 |
| Minecraft | Java Edition 26.3 |
| Rust | 1.99.1, aarch64-apple-darwin |
| Horizon Launcher | 0.2.78 |
| Basis-Engine und SDK | `0b14f8acfd97fa2c750e42795249dcc981178ca4` |
| Erweiterte Engine und SDK | `86ad8bd7602265965332665b8a949843d6f35b63` |
| Im Launcher installiert, erweitert | `native-86ad8bd-4f8a6d62a91d` |
| Im Launcher installiert, Basis | `native-0b14f8a-2815153fa74d` |
| Mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |
| Fabric-Referenz | 26.3, Loader 0.19.5, Fabric API 0.166.0+26.3, Ukulib 2.2.1+26.3, Mod Menu 21.0.0 |

## Automatisiert

- `cargo fmt --check`, `cargo build --release --locked`, `cargo test --locked` und `cargo clippy --all-targets --locked -- -D warnings` waren erfolgreich. Neun Rust-Tests prüfen Standards, TOML, Filter, Geometrie, Haltbarkeitswerte, Versätze und Warnzustand.
- Im SDK-Kandidaten für die Animation liefen 199 Tests in `horizon-items` erfolgreich durch, drei bestehende Tests waren als ignoriert markiert. Der neue NBT-Test prüft, dass Kopien den Aufnahmetimer übernehmen und gespeicherte Stacks ohne Timer geladen werden.
- Der SDK-UI-Test `the_mods_page_opens_the_folder_and_a_native_mods_settings` prüft beide Config-Wege. Ein Mod mit Standardfeldern öffnet die Standardseite. Ein Paket mit eigener Seite und ohne Standardfelder löst die Öffnung aus und behält die Mods-Liste als Rücksprungziel.
- Der kleine native Probe-Mod wurde im Launcher kompiliert, im Spiel geladen und zeichnete einen Hinweis über die GUI-Schnittstelle. Die tatsächlich paketierten nativen Rust-Quellen durchliefen Clippy mit `-D warnings` gegen das jeweils passende SDK. Horizons Prebuilt-Smoke-Test baute zwei Starter-Mods und den Client aus dem finalen erweiterten SDK.
- Beide HMOD-Dateien wurden mit `cargo-horizon-mod horizon-mod check` validiert. Archivprüfung, Ressourcenprüfung und der Vergleich deterministischer Wiederholungsbuilds waren erfolgreich. Die Mod hat keine externen Laufzeitabhängigkeiten auf Fabric, Java oder Ukulib.

## Laufzeit

- `Uku-Armor-Fabric-Ref`: Spielstart mit der geprüften Original-JAR, erzeugte TOML mit 22 Feldern, geladene Welt, Ausstattung mit festen Schadenswerten, Screenshots für Standard, Zahlen, vertikales HUD und Style-Tab. Der Testtreiber blieb außerhalb der Publikation.
- `Uku-Armor-Rust-Test`: Installation über `native-build`, Spielstart, Clientdaten für Helm, Stiefel, Schwert und Schild. Horizon protokollierte die Wiedergabe von `ukus_armor_hud:armor_breaking`. Das HUD zeigt die Original-Warnpixel und Vanilla-Itemmodelle. Für den Vergleich kamen beide Bilder aus einem 1708 × 960 Pixel großen Fenster bei GUI-Skalierung 2. Hintergrundszene und Textschatten hängen von der Engine ab.
- `tools/verify_title_settings.py` öffnete das benutzerdefinierte Menü der erweiterten Alpha.3 aus Horizons **Mods**-Liste in einem Client ohne Welt. **Done** speicherte eine geänderte Handanzeige. **Reset To Default** stellte den Standardwert wieder her. Beide Aktionen kehrten zum ausgewählten Eintrag zurück. Die Aufnahmen zeigen das Original-Icon, den MIT-Hinweis und die drei Tabs bei 2560 × 1440 Bildpixeln.
- Der Spieltest des Basispakets öffnete die drei Tabs, löste Reset aus, änderte Anzeige und Layout und schrieb den X-Offset `-7` über das native Texteingabefeld. Das HUD zeigte 3 %, 89 %, 4 % und 4 % mit der Haupthand links. Der Schieberegler speicherte 51 %. Ein ungültiger Offset sperrte **Done**, zeigte einen Tooltip und ließ die TOML unverändert. Vertikales Layout, GUI-Skalierung 3, Wechsel in den Nether und Rückkehr in die Oberwelt wurden ebenfalls geprüft.
- Derselbe Spieltest lief bei 1708 × 960 und 2048 × 1280 Bildpixeln durch. Die Alpha.3-Basis bestand den erneuten Lauf bei 2560 × 1440 Bildpixeln. Alle drei Läufe nutzten GUI-Skalierung 2 und 3.
- `tools/verify_layouts.py` erzeugte 18 Aufnahmen im Basispaket. Die Aufnahmen bestätigen vier Stile, fünf Anker, vier Sichtbarkeitsregeln, leere Slot-Symbole, die umgekehrte Reihenfolge und das Ausblenden bei leerer Ausrüstung.
- Die Screenshot-Paare der erweiterten Pakete messen bei GUI-Skalierung 2 jeweils **+52 Bildpixel** für Bossleiste und Statuseffekt. Die Untertitel rückten bei zwei sichtbaren Slots **34 Bildpixel** und bei vier Slots **114 Bildpixel** nach oben. Das entspricht +26, −17 und −57 GUI-Pixeln. `tools/verify_overlays.py` reproduziert die Aufnahmen.
- In den Laufzeittests des erweiterten Pakets verschob die rechte Rüstungsleiste beim Wechsel vom Eisenschwert zur Netherit-Axt um 46 Bildpixel nach rechts und anschließend wieder zurück. Bei GUI-Skalierung 2 entspricht das den 23 GUI-Pixeln des Originals.
- Die erweiterte Alpha.3-HMOD lief im Einzelspieler und auf einer separaten Loopback-LAN-Testinstanz auf `127.0.0.1`. Der Host lief ohne Armor HUD. Der Gast zeigte die serverseitig angelegte Diamanthaube mit Resthaltbarkeit 13 und den Schild mit Resthaltbarkeit 16. `tools/verify_observer.py` bestätigte außerdem die Handanzeigen des beobachteten Hosts bei leeren Händen des Gasts. Der Screenshot zeigt **16** am Schild und **10** am Schwert des Hosts. Eine weitere Schadensänderung am Helm des Hosts löste am beobachtenden Client den Warnton aus.
- Der erweiterte Alpha.3-Client startete erneut, öffnete die frische Kreativwelt `UkuArmorTitleRestart` und behielt die SHA-256-Prüfsumme seiner TOML bei. Die gespeicherte Testwelt `UkuArmorTitleFinal` brach beim Laden per Direktstart und vom Titel aus mit `End of stream` ab. Eine Kopie derselben Welt brach im modfreien Build derselben SDK-Revision mit derselben Meldung ab, nachdem der Hinweis auf die fehlende Mod bestätigt worden war. Beide Alpha.2-Varianten hatten ihre jeweiligen gespeicherten Testwelten zuvor erfolgreich neu geöffnet.
- J öffnete das Menü, K schaltete das HUD aus und wieder ein und F1 blendete es mit dem Vanilla-HUD aus. Der Bildausschnitt mit der Diamanthaube enthielt 108, 0, 108 und 0 passende Farbpixel. Die Tasten waren im Testprofil belegt und sind bei einer frischen Installation unbelegt.
- Der Warnton spielte nach verändertem Ausrüstungsschaden auch bei ausgeschaltetem Warnsymbol. Bei unverändertem Schaden wiederholte er sich nicht. Mit ausgeschaltetem Warnton blieb der Ereigniszähler nach einer weiteren Schadensänderung gleich.
- Für die Item-Pop-Animation übernahm das Fabric-Original beim Anlegen des Helms vier Ticks aus der Hotbar. Im Bild maß der animierte Helm bei GUI-Skalierung 2 **10 × 18 Pixel**, in Ruhe **16 × 14 Pixel**. Das finale erweiterte Horizon-Paket maß **10 × 17** und **16 × 14 Pixel**. Die Messung verwendet den farbigen Teil des Helms und verschiedene Zwischenframes. Im Basis-Negativtest betrugen beide Maße **16 × 14 Pixel**.
- `tools/verify_widget_feedback.py` prüfte beim finalen erweiterten Paket die Standardwerte nach Reset und den nativen gelben System-Toast. Im **Position**-Tab erschien **X Offset** beim Tab-Fokus am linken Feldrand und per Maus am Zeiger. Der Screenshot ohne Fokus oder Hover zeigt das Feld ohne Tooltip.
- `tools/verify_item_pop.py` nutzt Pillow für den Bildnachweis. Für eine reproduzierbare Bestätigungsverzögerung startet `python3 tools/loopback_delay.py HOST_PORT` ein lokales Relay mit 160 ms in Richtung Testhost. Die Mod verbindet sich von der Testinstanz mit `127.0.0.1` am ausgegebenen Port. `verify_item_pop.py` erhält den Steuersocket beider Instanzen über `--socket` und `--host-socket`.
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
| Basis | `target/horizon-mod/ukus_armor_hud.hmod` | `8189cc5145bcb04ac1a0c5fd80a8e2babf9ce75f8ebc6bf76d428c910cb77a3d` |
| Erweitert | `target/horizon-mod/client-hud/ukus_armor_hud.hmod` | `b101e018c5bd8362e87c84419a90572b37dd80ba8a90b36e7c68fb54915526ff` |

Die Original-JAR behielt ihre SHA-256-Prüfsumme. Alle 38 Datei-Einträge des entpackten Referenzordners stimmen byteweise mit der JAR überein. Der Port lud ausschließlich die neu angelegten Testprofile. Die zuletzt geänderte Datei unter `BKSchlecht` datierte bei der Prüfung vor dem ersten Arbeitsauftrag.

## Grenzen des Tests

- **Beobachtete Mitspieler im Basispaket.** Horizons `ClientHost::camera_entity` liefert den Kamera-Handle. Die Ausrüstungsabfrage in `native_living_read_target` akzeptiert clientseitig ausschließlich den lokalen Spieler. Die erweiterte Variante behebt das mit dem lesenden Zugriff auf die synchronisierten Ausrüstungspakete der beobachteten Entität.
- **Aufnahmeanimation im Basispaket.** Die unveränderte Horizon-Engine stellt in diesem Build nur eigene Hotbar-Timer bereit. Der erweiterte SDK-Build überträgt den Aufnahmezustand beim Inventartransfer, bis er abläuft oder die Serverbestätigung den Stack ersetzt.
- **Tastatur im Titelmenü.** Der Titeltest prüft Öffnen, Ändern, Speichern und Reset mit den sichtbaren Schaltflächen. Der Steuersocket verlangt für `key` eine geöffnete Welt. Escape im titelbasierten Einstellungsmenü ist daher als offen erfasst. Tastaturbedienung im Spiel wurde separat geprüft.
- **Bedrockify.** Die optionale Originalintegration liest Safe Area und HUD-Deckkraft aus Bedrockify. Die vorhandene Mod ist eine Fabric-Erweiterung. Für den nativen 26.3-Client war kein Bedrockify-Anbieter und keine entsprechende gemeinsame Konfigurationsschnittstelle vorhanden. Das Layout arbeitet daher mit dem normalen Horizon-Bildschirmbereich.
- **Performance.** Vier Läufe à 4 Sekunden wechselten in derselben Szene des Basispakets zwischen ausgeblendetem und sichtbarem HUD. Bei rund 30 FPS im Hintergrund lag das CPU-Frame-P50 bei 1,83–1,85 ms ohne HUD und 1,67–1,89 ms mit HUD. Das GPU-Frame-P50 lag bei 6,05–6,06 ms ohne HUD und 6,08–6,09 ms mit HUD. Die kurze Messung eignet sich als Prüfung auf grobe Einbrüche in dieser Szene.
