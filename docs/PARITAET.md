# Paritätsmatrix

Referenz ist die lokale Fabric-JAR 0.14.0+mc26.3. [Referenz und Ressourcen](ORIGINAL.md)

| Status | Bedeutung |
|---|---|
| Spiel | Im Spiel verifiziert |
| Auto | Ausschließlich automatisiert getestet |
| Offen | Implementiert, der jeweilige Fall wurde noch nicht verifiziert |
| Teil | Teilweise implementiert |
| Fehlt | Nicht implementiert |
| Blockiert | Durch einen nachgewiesenen technischen Blocker eingeschränkt |

| Funktion | Originalreferenz | Rust-Implementierung | Prüfung und Ergebnis | Status / Abweichung |
|---|---|---|---|---|
| Nativer Start und Mod-Identität | Fabric-Entrypoint und Manifest | `horizon-mod.toml`, `horizon.rs` | Horizon-Validator, Launcher-Probe und Installation in der Testinstanz | Spiel. Horizon-ID erzwingt Unterstriche. |
| Konflikt mit `armor_hud` | `fabric.mod.json`, `breaks` | `[incompatible]` im Horizon-Manifest | Native Paketregel vom Validator akzeptiert. Kein zweiter nativer Port für einen Laufzeitkonflikttest installiert. | Auto |
| Vier Ausrüstungsslots und Reihenfolge | `InventoryMenu.SLOT_IDS`, `ArmorHudMod.getArmorItems` | `COLLECT`, `Snapshot`, `Layout` | Slotdaten und Screenshots mit Diamanthaube, Goldharnisch, Kettenbeinschutz und Eisenstiefeln, in beiden Reihenfolgen | Spiel |
| Equip, Entfernen, Wechsel, Beschädigung | `getItemBySlot`, `extractSlot` | `LivingRef::equipment`, native ItemStack-Dekoration | Testbefehle mit vier Schadenswerten und Ersatz durch Luft. Selektionswechsel und kontinuierlicher Schaden siehe Testprotokoll. | Spiel für geprüfte Fälle |
| Itemmodell, Haltbarkeitsbalken und leere Slot-Sprites | `ArmorHudRenderer.drawArmorHud`, `Hud.extractSlot`, `InventoryMenu.TEXTURE_EMPTY_SLOTS` | `DrawContext::gui_draw_item_with`, `EMPTY` | Modell und Balken in Referenz und Port sichtbar. | Spiel |
| Aufnahmeanimation beim sofortigen Anlegen | `Hud.extractSlot`, `ItemStack.copy`, `Equippable.swapWithEquipmentSlot` | `camera_equipment_pop`, `gui_draw_item_pop` | Fabric übernahm nach dem Anlegen vier Ticks aus der Hotbar. Im LAN-Test mit verzögerter Bestätigung maß der Helm im finalen Horizon-Paket 10 × 17 Bildpixel und in Ruhe 16 × 14. In der Fabric-Aufnahme waren es 10 × 18 und 16 × 14. | Spiel im erweiterten SDK. Statische Slotmodelle im Basispaket. |
| Haltbarkeit als Zahl oder Prozent, inklusive unbeschädigter Items | `ArmorHudMod.getDurabilityText`, `ItemStack.getBarColor` | `Gear::durability_text`, `bar_color` | Referenzbild mit 13 / 175 / 16 / 10, Horizon-Aufnahme mit 3 % / 89 % / 4 % / 4 %, Rust-Test für den leeren Prozenttext bei vollen Items | Spiel für Zahlen und Prozent. Auto für Prozent bei unbeschädigtem Item. |
| Primär- und Nebenhand | `renderMainAndOffhand` | `draw_hands`, `offhand_extras`, `mainhand_text` | Schild, Schwert, Nebenhandwarnung und Textkontur in beiden Positionen der Haupthand aufgenommen. | Spiel |
| Warnregel als absoluter ODER prozentualer Schwellwert | `shouldShowWarning`, `isDamageableItem` | `Gear::warns`, `ItemResource` | Schadhafter Helm/Schild sichtbar, Stiefel ohne Warnung, Rust-Tests für Filter | Spiel für gezeigte Schwellen. Benutzerdefinierte Komponenten nach API gelesen. |
| Warnsymbol und Bobbing | `warn.png`, `Hud.random.nextInt` | `draw_extras`, `bob_offset` | Original-PNG und Warnsymbole im Spiel, Rust-Test für den Offsetbereich | Spiel für Symbol, Auto für Offsetbereich. Eigener Zufallszustand. |
| Warnton, keine Wiederholung bei gleichem Schaden, Handfilter | `MixinMinecraft`, `shouldPlayBreakSound` | `BreakWarning`, `play_local_sound` | Horizon meldete zwei echte Wiedergaben, Audio-Untertitle im Screenshot. Rust-Test prüft Scan-Reihenfolge und Handwechsel. | Spiel für Sound, Auto für Handfilter |
| Vier Sichtbarkeitsregeln und Umkehrung | `WidgetShown`, `getArmorItems`, `isReversed` | `Layout::new` | Alle vier Filter, ausgeschaltete Slotsymbole sowie das Verhalten bei leerer Ausrüstung aufgenommen. Reihenfolge in beiden Richtungen geprüft. | Spiel |
| Vier Hintergründe und zwei Orientierungen | `drawArmorHud`, gecroppte Vanilla-Sprites | `Layout::background`, `draw_background` | Alle vier Hintergründe, beide Orientierungen und Rust-Test für Rundungen | Spiel |
| Fünf Anker, Seite, zwei freie Offsets | `getWidgetRect` | `Layout::new` | Alle fünf Anker im Spiel aufgenommen. X-Offset `-7` im Menü, Y-Offset `4` im Layouttest. Java-Geometrie mit Rust-Assertions abgeglichen. | Spiel |
| Abstand für Nebenhand und Angriffsanzeige | `OffhandSlotBehavior`, Java `getAttackStrengthScale(0)` | `Layout::new`, `gui_options` | Nebenhand in den Laufzeitbildern berücksichtigt. Ausweichen und Rückkehr beim Waffenwechsel im finalen SDK-Build gemessen. | Spiel im SDK-Lauf. Blockiert für den dynamischen Cooldown des Basispakets. |
| Bossleisten verschieben | `MixinBossHealthOverlay` | `Layout::pushes`, SDK `shift_vanilla_layer_y` | Basisschnittstelle kann eine Ebene ausblenden, aber nicht verschieben. Rust-Test prüft den Y-Versatz. | Spiel im erweiterten Build. Blockiert im Basispaket. |
| Statussymbole verschieben | `MixinHud.extractEffects` | `Layout::pushes`, SDK `shift_vanilla_layer_y` | Wie Bossleisten, eigener Anker oben rechts. | Spiel im erweiterten Build. Blockiert im Basispaket. |
| Untertitel verschieben | `MixinSubtitleOverlay` | `Layout::pushes`, SDK `shift_vanilla_layer_y` | Rust-Test für vertikalen Widget-Fußabdruck. | Spiel im erweiterten Build. Blockiert im Basispaket. |
| F1, Menü und Kamera | Hotbar- und Kamerahooks, `getCameraPlayer` | `gui_layer_post`, `render_gui_post`, lokaler `PlayerRef`, `observed_player_equipment` | F1 im Spiel geprüft. Im LAN erschien beim Beobachten eines Spielers die Haltbarkeit seines Schilds und Schwerts. Ein Schadenswechsel seiner Rüstung löste den Warnton aus. | Spiel im SDK-Lauf. Blockiert für entfernte Kameraspieler im Basispaket. |
| Unbelegter Toggle und Rückmeldung | `Ukutils.registerToggleBind` | `KeyRegistration`, `notice` | Ein Standardbind ist unbelegt. Rückmeldung enthält ON/OFF. | Spiel. K blendete das HUD aus und wieder ein. |
| Drei Menütabs, Schalter und Reihenfolge | `ArmorHudConfigScreen`, `TabbedConfigScreen` | `settings.rs` | Java-Screen und Horizon-Menü geöffnet, alle Tabs und Schaltergruppen im Port erreicht. | Spiel. Kleine Abweichungen bei Textschatten und Hintergrund durch die Engine. |
| Einstieg aus dem Titelmenü | `UkulibIntegration`, Mod Menu | Horizon **Mods → Config**, `horizon:config-screen`, `settings.rs` | Weltloser Client öffnete den Style-Tab. **Done** speicherte den geänderten Wert und **Reset To Default** stellte den Standard wieder her. Beide kehrten zum ausgewählten Eintrag zurück. | Spiel im erweiterten Build. Tastatur-Schließung am Titel noch offen. |
| Numerische Felder, Schieberegler, Tooltips und Reset | `TypedInputOption`, `DoubleSlider`, `BaseConfigScreen` | `Settings` | Native EditBox schrieb `-7` nach Mausfokus, Rücktaste, Texteingabe und Enter. Slider speicherte 51 %. Ungültiger Offset sperrte **Done** und zeigte einen Tooltip. Reset schrieb die Standardwerte. Der System-Toast und die Zeiger- und Fokuspositionen des Offset-Tooltips wurden aufgenommen. | Spiel im erweiterten Paket. Im Basispaket erscheinen Tooltips beim Zeiger und Reset meldet sich in der Aktionsleiste. |
| 22 Standardwerte, TOML, Instanzpfad und Speicherung | `ArmorHudConfig`, Ukulib `ConfigManager` | `Config`, `ConfigFiles` und Ladehooks | Java-Defaultdatei und Port-TOML stimmen überein. Rust-Roundtrip verifiziert. | Spiel für Erstellung. Bytegleiche TOML nach Neustart und Spielstart der erweiterten Alpha.3. |
| Welt, Dimension und Mehrspieler | Kamera-/Clientabfragen des Originals | Hooks lesen den aktuellen Clientzustand ohne Servermod | Lokale Welt, Dimension und LAN getestet. Der Wiederladefehler einer gespeicherten Testwelt trat auch im modfreien Build auf. | Spiel für Einzelspieler, Dimensionswechsel und Loopback-LAN. Grenzen siehe Testprotokoll. |
| Optionale Bedrockify-Integration | `BedrockifyCompat` | Geometrie unterstützt Safe-Area-Parameter, native Standardwerte nutzen null und volle Opazität | Im getesteten SDK fehlt ein Anbieter. Die Modrinth-API listete am 29.11.2026 null BedrockIfy-Builds für 26.3. [Offizielle Releases](https://github.com/juancarloscp52/BedrockIfy/releases) | Blockiert. Ein Horizon-Anbieter für HUD-Opazität und Safe Area fehlt. |

Die Anzeige folgt der Minecraft-GUI-Skalierung. Im erweiterten Horizon-Build ist die Konfiguration zusätzlich zum Befehl und zur Tastenbelegung über **Mods → Config** erreichbar.
