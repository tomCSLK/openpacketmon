# Windows-Version von openpacketmon

Angelegt 2026-10-30, ergänzt bis 2026-12-15 (signierter Installer im Release v0.5.6). Diese Datei beschreibt, was nötig ist, um das Projekt auf einem Windows-Rechner fortzusetzen und dort eine
Windows-Version zu bauen und zu testen.

**Stand (2026-12-15):** Der signierte Installer 0.5.6 ist im Release `v0.5.6` (direkt hierunter, Ergebnisse unter „Ergebnis unter
Windows“). Offen sind die Punkte am Ende von Abschnitt 8.

**0.5.6 (released 2026-12-15 unter Linux, Tag `v0.5.6` auf Commit `218ade0`; signierter Windows-Installer am selben Tag
hinzugefügt).** Inhalt (`CHANGELOG.md` unter „[0.5.6]“):
- **Export** (`PLAN.md` 5.12): „Exportieren …“ auf den Seiten Pakete und Paket; Dialog mit Format PCAP, CSV oder Text, den Paketen
  (alle, die des Filters, die ausgewählten, „Dieses Paket“), bei CSV dem Trennzeichen (Komma, oder Semikolon mit BOM für Excel), bei
  Text den Schichten und dem Hex-Dump. Geschrieben im Hintergrund in Blöcken, mit Fortschritt und „Abbrechen“ (löscht die halbe Datei).
  Die Wahl steht danach in `conf.toml` unter `[export]`.
- **Mehrfachauswahl** in der Paketliste: Strg+Klick, Umschalt+Klick, Umschalt+Pfeil, Strg+A, Esc; Leiste „N Pakete ausgewählt“,
  Kontextmenü einer Zeile.
- **Datei öffnen statt Aufzeichnung** (`PLAN.md` 5.13): mit der Quelle Aufzeichnungsdatei „Datei öffnen“, beim Lesen „Datei wird
  gelesen“ ohne Pausieren, danach „Datei schließen“ ohne Rückfrage und „Andere Datei öffnen …“; **Strg+O** von jeder Seite.
- Die Korrektur für Rust 1.100 (`PLAN.md` 5.9, bisher nur im Windows-Test-Paket 0.5.5) und serde_json 1.0.157 (RustSec).
- Gegenüber dem Linux-Test-Paket 0.5.6 dazu: Plural „1 packet with a finding“ in der Übersicht, Bilder im README (neuer
  ignorierter Test `gui::tests::readme_shots` mit `src/gui/tests/demo.rs`; braucht `GUI_SHOTS` und Netz, unter Windows nicht nötig).

Unter Linux geprüft (vor dem Release, `dev/release.sh` und CI): alle Tests grün (449 im Hauptprogramm, 4 ignoriert; MCP, Helfer,
Live-Test und Parser wie bei 0.5.4), Clippy, fmt, `cargo deny`, Lizenzhinweise. Vom Nutzer unter Linux getestet („funktioniert“,
2026-12-15). Ein Windows-Test des Test-Pakets lief nicht; die Prüfliste unten galt deshalb für den Release-Bau.

**Ergebnis unter Windows (2026-12-15, Schritte 1–7 unten, jeweils auf Ansage des Nutzers):**
- Vom Tag `v0.5.6` gebaut mit **Rust 1.100.0** (stable; das angebotene 1.100.1 bewusst nicht installiert, weil Smart App Control neue
  Werkzeuge erst wieder sperren könnte). Release-Bau ohne Warnung; Smart App Control sperrte nacheinander Build-Skripte und
  Proc-Macro-DLLs (Release-Bau 13 Läufe, Tests 9 Läufe mit dem Skript aus „Proc-Macro-DLLs“ unten), nicht `rustc` oder `cargo`.
- `cargo test --workspace -j 4` grün: 450 im Hauptprogramm (4 ignoriert), 6 MCP, 4 + 4 im Helfer, 2 im Live-Test (3 ignoriert),
  2 im Parser; die 8 Export-Tests, `config::export::tests` und die drei neuen GUI-Tests liefen, in `%TEMP%` blieb keine
  `openpacketmon-export-*` übrig.
- `dumpbin`: beide Programme importieren `WaitOnAddress` und `WakeByAddress*` aus `api-ms-win-core-synch-l1-2-0.dll`, keines aus
  `vertdll.dll`. `dumpbin` ist nicht im Pfad der normalen PowerShell; seit einem Update von Visual Studio liegt es unter MSVC
  `14.52.37025` (`…\VC\Tools\MSVC\14.52.37025\bin\Hostx64\x64\dumpbin.exe`). `dev\build-installer.ps1` sucht es selbst.
- Prüfliste von Hand (Schritt 4) mit `target\release\openpacketmon.exe`: vom Nutzer geprüft, alles in Ordnung.
- Installer `openpacketmon-0.5.6-setup.exe`, **10 750 840 Bytes**, SHA-256
  `da09aadcd4b16b95b8e7a200eeed73d9ca877ac81c3a98b39cc84e98f787e9b1`; Installer und beide Programme signiert (Certum, SHA-256,
  RFC-3161-Zeitstempel), `signtool verify /pa /all` dreimal „Successfully verified“; die Prüfung mit `dumpbin` im Skript lief ohne
  Abbruch. Vom Nutzer als Update über 0.5.5 installiert, ohne Probleme.
- Mit `dev/release.sh --add-windows … --publish` zu `v0.5.6` hinzugefügt (Probelauf vorher), `SHA256SUMS` neu, alle drei Dateien
  nach dem Hochladen „OK“. Release-Text: Zeile „the signed installer follows …“ durch den Absatz Windows unten ersetzt („added on
  2026-12-15“). Das Release hat vier Dateien und ist „Latest“.

Reihenfolge unter Windows (wie bei v0.5.4, Repo-Ordner, PowerShell; Schritt 6 in Git Bash; am 2026-12-15 so ausgeführt, Ergebnis oben):
1. **Holen:** `git fetch --tags`, `git pull` auf `main`, dann `git checkout v0.5.6` (der Installer muss zum Tag passen;
   `dev/release.sh --add-windows` prüft, dass sich der Programmcode seit dem Tag nicht geändert hat). Prüfen: `Cargo.toml` sagt
   `0.5.6`, `git describe --tags` sagt `v0.5.6`. Am Ende `git checkout main`.
2. **Rust:** mit dem aktuellen **stable** bauen, nicht mehr mit 1.99.1 (die Korrektur aus 5.9 ist drin). In der PowerShell
   `$env:RUSTUP_TOOLCHAIN` nicht setzen (falls aus einer alten Sitzung gesetzt: `Remove-Item Env:RUSTUP_TOOLCHAIN`), `rustc --version`
   sollte 1.100.x zeigen. Bringt `rustup update` eine neuere Fassung (1.101 erscheint um den 2026-12-24), ist das in Ordnung: die
   Prüfung mit `dumpbin` in Schritt 3 und im Installer-Skript fängt den alten Fehler ab. Sperrt Smart App Control neue Werkzeuge oder
   Bau-Skripte: Abschnitte „Rust 1.100“ und „Proc-Macro-DLLs“ weiter unten (Datei löschen, neu bauen).
3. **Bauen und testen:** `cargo build --release --workspace` (soll ohne Warnung bauen) und `cargo test --workspace -j 4` (mit vollem
   `-j` ging einmal der Speicher aus). Erwartet: 450 im Hauptprogramm (einer mehr als unter Linux, der Windows-Test in
   `src/gui/tests.rs`), 4 ignoriert; neu seit 0.5.4 sind `view::export::tests` (8), `config::export::tests` (1) und die GUI-Tests
   `packets_are_chosen_with_ctrl_and_shift_and_exported`, `the_packet_page_exports_its_packet`,
   `a_file_read_is_closed_without_a_question`. Die Export-Tests schreiben in `%TEMP%` (`openpacketmon-export-*`) und räumen auf.
   Danach `dumpbin /dependents target\release\openpacketmon-capture.exe` und `…\openpacketmon.exe`: keins darf `vertdll.dll` nennen.
4. **Von Hand prüfen** (Release-Fassung `target\release\openpacketmon.exe`, Npcap installiert): Prüfliste unten. Befunde hier
   eintragen; bei einem Fehler **nicht** hochladen, sondern melden (dann braucht es eine 0.5.7, ein Release lässt sich nicht still
   austauschen).
5. **Installer bauen und signieren** (Abschnitt 6.1): SimplySign Desktop anmelden, dann
   `powershell -ExecutionPolicy Bypass -File dev\build-installer.ps1 -CertSha1 5A5AE6506A7649F1FFBD9856FB22E63E39D98C17`
   → `target\installer\openpacketmon-0.5.6-setup.exe` (das Skript prüft auch die Importe mit `dumpbin`); `signtool verify /pa /all`
   für Installer und beide Programme (dreimal „Successfully verified“). Als **Update über die installierte Fassung** (0.5.4 oder
   0.5.5) installieren, starten, rechts unten in der Statusleiste steht „openpacketmon 0.5.6“; die Pflicht-Punkte der Prüfliste mit der installierten
   Fassung wiederholen. Größe und SHA-256 notieren (`Get-FileHash target\installer\openpacketmon-0.5.6-setup.exe`).
6. **Zum Release hinzufügen** (Git Bash, Repo-Ordner, noch auf dem Tag, `gh` angemeldet):
   - Probelauf ohne Hochladen: `dev/release.sh --add-windows target/installer/openpacketmon-0.5.6-setup.exe`. Das Skript prüft Version
     im Dateinamen, Signatur und dass der Programmcode dem Tag entspricht.
   - Dann mit `--publish`: lädt den Installer hoch, schreibt `SHA256SUMS` neu und prüft die drei Dateien nach dem Hochladen („OK“).
   - **Release-Text:** `gh release view v0.5.6 --json body -q .body > notes.md`, in `notes.md` die Zeile, die mit `**Windows:**`
     beginnt, ganz durch den Absatz unten ersetzen, dann `gh release edit v0.5.6 --notes-file notes.md`; `notes.md` danach löschen
     (nicht committen). Auf der Release-Seite prüfen: vier Dateien, Absatz Windows, Bilder werden angezeigt.
7. **Doku:** `git checkout main`, `git pull`. Ergebnisse (Rust-Fassung, Tests, Größe und SHA-256 des Installers, Signatur, Update,
   Befunde der Prüfliste) hier unter 0.5.6 eintragen, den Absatz „Als Nächstes“ oben ersetzen; in `PLAN.md` oben „Stand“ (Release
   v0.5.6) und 5.12/5.13 („Von Hand offen“ nachziehen) und Punkt 9 der offenen Punkte, in `CLAUDE.md` („Windows-Installer folgt vom
   Tag“ ersetzen) und in der Zeile von `~/Claude/Projekte/CLAUDE.md` (falls auf dem Windows-Rechner vorhanden; „offen der signierte
   Windows-Installer dazu“ streichen); committen und pushen auf Ansage.

**Absatz Windows für den Release-Text** (ersetzt die Zeile `**Windows:** the signed installer follows …`; so eingetragen):

```
**Windows** (added on 2026-12-15): for Windows 10 and 11, 64-bit, run `openpacketmon-0.5.6-setup.exe`. The installer and the programs are signed (Certum, "Open Source Developer Thomas Waldemar Cieslik"), so Smart App Control lets them run; SmartScreen may still warn while the installer is new. By default it installs for the current user, without administrator rights. Capturing needs [Npcap](https://npcap.com/#download), which is not included and comes with its own license terms; install it with "WinPcap API-compatible Mode" ticked. The program code is the same as for Linux at this tag.
```

**Prüfliste 0.5.6** (eine `.pcap` oder `.pcapng` bereitlegen, gern eine große mit mehr als 100 000 Paketen, und einen Ordnernamen mit
Umlaut, z. B. `%USERPROFILE%\Documents\Prüfung`):
- **(Pflicht) Knöpfe je Quelle:** Seite Aufzeichnung, Quelle „Aufzeichnungsdatei“: oben in der Kopfleiste und unten steht „Datei öffnen“ (Symbol
  Datei); Quelle „Netzwerkadapter“ und „IPFIX-Kollektor“: „Aufzeichnung starten“. Auf leeren Seiten (z. B. Pakete ohne Aufzeichnung)
  richtet sich der Knopf nach der gespeicherten Quelle.
- **Datei lesen:** „Datei öffnen“ liest die Datei; bei einer großen Datei zeigt die Kopfleiste „Datei wird gelesen“ ohne Pausieren-Knopf,
  danach „Datei gelesen“ mit X. Karte: „Datei vollständig gelesen“, „Zeitspanne … min“, Knöpfe „Datei schließen“ und „Andere Datei
  öffnen …“, Hinweis „Die gelesenen Daten werden verworfen, die Datei bleibt unverändert.“
- **(Pflicht) Schließen:** „Datei schließen“ (Karte und X oben) schließt ohne Rückfrage; die Seite Aufzeichnung steht wieder mit der Quelle Datei
  da. Die Datei lässt sich danach im Explorer umbenennen oder löschen (unter Windows hielt früher ein offener Griff Dateien fest).
- **(Pflicht) Strg+O:** von einer anderen Seite (z. B. Statistik) öffnet den Windows-Dateidialog mit Filter „PCAP“; die gewählte Datei wird sofort
  gelesen (BPF-Filter und Paketspeicher aus den Einstellungen). Mit einer offenen Datei: schließt sie und liest die neue. Während einer
  Aufzeichnung am Adapter: nur der Hinweis „Erst die laufende Aufzeichnung beenden, dann eine Datei öffnen.“, kein Dialog.
- **„Andere Datei öffnen …“** auf der Karte: wie Strg+O.
- **(Pflicht) Mehrfachauswahl** (Seite Pakete): Klick wählt eins; Strg+Klick nimmt weitere dazu bzw. heraus, oben erscheint „N Pakete
  ausgewählt“ mit „Exportieren …“ und „Auswahl aufheben“; Umschalt+Klick wählt den Bereich vom letzten Klick; Umschalt+↓/↑ erweitert;
  Strg+A wählt alle angezeigten (mit Filter nur die passenden); Esc hebt auf. Rechtsklick auf eine Zeile: Kontextmenü „Exportieren …“,
  „Auswahl aufheben“. Die Tastenhilfe (?) nennt die Kürzel. Die Leiste unten sagt „passen zum Filter“.
- **(Pflicht) Export CSV:** Dialog über „Exportieren …“; Format CSV, „Ausgewählte (N)“ vorgewählt, wenn mehrere gewählt sind. „Speichern …“
  öffnet den Windows-Speichern-Dialog mit `openpacketmon-JJJJMMTT-hhmmss.csv` und Filter „CSV“; in den Ordner mit Umlaut speichern.
  Meldung „Gespeichert: <Pfad>“. **In Excel öffnen** (Doppelklick): mit **Semikolon** müssen die Spalten getrennt und Umlaute richtig
  sein (BOM); mit **Komma** zeigt das deutsche Excel vermutlich alles in Spalte A, das ist so erwartet (Komma ist für LibreOffice,
  Import-Assistent oder englische Einstellungen). Eine Info, die mit `-` oder `=` beginnt, steht mit `'` davor und wird nicht gerechnet.
- **Export Text:** mit „Schichten“ (Standard) und einmal mit „Bytes als Hex-Dump“; die `.txt` im Editor öffnen: je Paket Kopfzeile,
  Zeile, Schichten eingerückt, Hex-Dump; Zeilenenden nur LF (der Editor von Windows 10/11 zeigt das richtig).
- **Export PCAP:** „Alle gespeicherten“ als `.pcap`, mit Wireshark öffnen (falls installiert): gleiche Paketzahl.
- **(Pflicht) Großer Export:** bei mehr als 100 000 Paketen Text mit Schichten: Warnung „… wird die Datei sehr groß“; nach „Speichern …“
  Fortschritt „Exportiere … N %“ mit Balken; „Abbrechen“ hält an, Meldung „Export abgebrochen.“, die halbe Datei ist gelöscht (unter
  Windows wichtig: die Datei muss vorher geschlossen sein, sonst schlägt das Löschen still fehl).
- **Seite Paket:** „Exportieren …“ neben Vorheriges/Nächstes, „Dieses Paket (N)“ vorgewählt.
- **Einstellungen:** nach einem Export steht in `conf.toml` (bei `confy` unter Windows im Ordner `%APPDATA%\openpacketmon\config`;
  sonst in `%APPDATA%` nach `conf.toml` suchen) ein Abschnitt `[export]` mit der letzten Wahl; der nächste Dialog startet damit.
- **Dunkel:** Dialog und Auswahl einmal im dunklen Design (Taste `t`) ansehen.
- Falls der Netzwerk-TAP verfügbar ist: der offene Test aus `PLAN.md` 5.8 (Promiscuous Mode unter Windows), Abschnitt „0.5.1 und
  0.5.2“ unten.

**Stand (2026-11-26):** Der signierte Installer 0.5.4 ist im Release `v0.5.4` (unten unter „v0.5.4“). Der Fehler mit Rust 1.100
und `vertdll.dll` ist im Code behoben (unten, `PLAN.md` 5.9); Windows baut wieder mit dem aktuellen stable. Offen sind die Punkte am
Ende von Abschnitt 8.

**0.5.5 (Test-Paket unter Windows, 2026-11-26, auf Ansage des Nutzers; kein Release, kein Tag):** die Korrektur aus `PLAN.md` 5.9,
sonst gleich 0.5.4. Version in `Cargo.toml` und `capture/Cargo.toml` auf 0.5.5, `cargo update --workspace --offline`, Lizenzliste
unverändert (`--check` grün). Mit **Rust 1.100** (stable) gebaut: Release-Bau ohne Warnung (im ersten Anlauf, Smart App Control
sperrte nichts), dann `dev\build-installer.ps1 -CertSha1 …`; die neue Prüfung mit `dumpbin` lief ohne Abbruch, beide Programme
importieren aus `api-ms-win-core-synch-l1-2-0.dll`. Installer `target\installer\openpacketmon-0.5.5-setup.exe`, 10 715 352 Bytes,
SHA-256 `558364f076bbfb82be1f266c409ab6d55871ad6ff30692ba0c38ff6d05035dc5`; Installer und beide Programme signiert (Certum,
SHA-256, RFC-3161-Zeitstempel), `signtool verify /pa /all` dreimal „Successfully verified“. Tests mit 1.100 wie unter
„Rust 1.100 baute einen kaputten Helfer“ unten (gleicher Code). **Vom Nutzer geprüft (2026-11-26):** als Update über 0.5.4
installiert, Aufzeichnung läuft ohne Probleme (ohne Korrektur stürzte der Helfer mit 1.100 beim ersten umkämpften Lock ab).
**Entschieden: kein eigenes Release für 0.5.5** (Nutzer, 2026-11-26). Für Nutzer ändert sich nichts (der Installer 0.5.4 ist mit
1.99.1 gebaut und läuft; unter Linux ist 0.5.5 gleich 0.5.4), ein Release würde nur die Update-Prüfung auslösen. Die Korrektur kommt
mit der nächsten Version, die Neues bringt (Nummer nennt der Nutzer, z. B. 0.5.6); deren Windows-Installer dann mit dem aktuellen
stable vom Stand des Tags bauen. Der Ablauf für ein Release unten in diesem Absatz gilt dann sinngemäß. Unter Linux bringt 0.5.5 nichts Neues (alles hinter `cfg(windows)`); ein `.deb` 0.5.5
nur, falls zum Release gewünscht. Für ein Release wie bei 0.5.4: unter Linux `dev/release.sh` (Tag `v0.5.5`), dann hier den Installer
vom Stand des Tags bauen und mit `dev/release.sh --add-windows` hinzufügen (der Installer muss zum Tag passen; der oben ist von
`main` vor dem Tag, Programmcode gleich, solange sich bis zum Tag nichts ändert).

**Stand (2026-11-09):** Windows läuft auf `main` (der Zweig `windows` ist seit 2026-11-02 übernommen). Debug- und Release-Fassung bauen,
die Tests sind grün; die Release-Fassung öffnet kein Konsolenfenster und trägt Icon und Versionsangaben. Adapter erscheinen mit ihrer
Beschreibung, ohne Npcap startet das Programm mit einem Hinweis, die C-Laufzeit ist statisch gelinkt. Den **Installer** (Inno Setup,
`dev/build-installer.ps1`, Abschnitt 6) gibt es mit Anleitung für Tester (`docs/windows-tester.md`); er ist mit dem Certum-Zertifikat
**signiert** und seit 2026-11-03 im Release `v0.4.0` (Abschnitt 6.1). Mitschnitt im Fenster und MCP sind geprüft. Was noch offen ist, steht
am Ende von Abschnitt 8. Die Punkte in Abschnitt 4 stammen aus einer Durchsicht des Codes auf dem Linux-Rechner, ergänzt um das, was unter
Windows aufgefallen ist.

**Rust 1.100 baute einen kaputten Helfer (Befund 2026-11-12, im Code behoben 2026-11-26).** Mit Rust 1.100
importiert `openpacketmon-capture.exe` die Funktionen `WaitOnAddress`, `WakeByAddressAll` und `WakeByAddressSingle` aus
`vertdll.dll` (Laufzeit für VBS-Enklaven) statt aus `api-ms-win-core-synch-l1-2-0.dll` und stürzt beim ersten Sperren ab
(`STATUS_ACCESS_VIOLATION` in `vertdll.dll`, Ereignis 1000 im Anwendungsprotokoll). Ebenso die Unit-Tests von `openpacketmon-capture`
(Programm) und `sniffnet-packet-parser`. `openpacketmon.exe` ist nicht betroffen. Ursache: `pcap` 2.5.0 hängt an `windows-sys` 0.36.1,
dessen mitgelieferte `windows.lib` (`windows_x86_64_msvc` 0.36.1) die drei Funktionen nur über `vertdll.dll` kennt (windows-rs
Issue #2027, behoben ab `windows-sys` 0.42). Sie steht in der Link-Reihenfolge vor `synchronization.lib` aus dem Windows SDK; bis
Rust 1.99 hat die Standardbibliothek die Funktionen vorher selbst aufgelöst, seit 1.100 nicht mehr. Der Helfer aus 0.5.0 (Rust
1.99.1) importiert richtig. Prüfen: `dumpbin /dependents target\release\openpacketmon-capture.exe` darf `vertdll.dll` nicht nennen.
Bis 0.5.4 sind die Windows-Fassungen deshalb mit Rust 1.99.1 gebaut (`$env:RUSTUP_TOOLCHAIN = '1.99.1'`).
**Korrektur (`PLAN.md` 5.9, 2026-11-26):** `capture/src/link_order.rs` verweist mit drei `#[used]`-Statics auf die drei Funktionen
aus `windows-sys` 0.61 (ohne `unsafe`); das eigene Objekt verlangt sie vor jeder Bibliothek, so gewinnt der richtige Import. Der
Helfer, openpacketmon (`src/main.rs`, per `#[path]`) und die Tests von `sniffnet-packet-parser` binden die Datei unter Windows mit
MSVC ein. `dev\build-installer.ps1` prüft beide Programme mit `dumpbin` und bricht vor dem Signieren ab, wenn eines aus `vertdll.dll`
importiert. Geprüft mit Rust 1.100: Release-Bau ohne Warnung; beide Programme, beide Debug-Programme und alle Testprogramme
importieren aus `api-ms-win-core-synch-l1-2-0.dll`; alle Tests grün (438 im Hauptprogramm, 6 MCP, 4 + 4 im Helfer, 2 im Live-Test,
2 im Parser). Mit 1.99.1 `cargo clippy -- -D warnings` und `cargo fmt --check` grün; der Release-Bau zur Gegenprobe scheiterte
an Smart App Control, das das Build-Skript von openpacketmon dauerhaft sperrte, nicht am Code. Unter
1.100 sperrt Smart App Control hier `rustdoc`, `cargo-clippy`, `cargo-fmt` und `cargo-deny` (unten, „Rust 1.100“); Doctests gibt es
in den betroffenen Crates keine, `clippy` und `fmt` laufen mit 1.99.1 (dort mit `rustup component add --toolchain 1.99.1 clippy
rustfmt` nachinstalliert), `cargo deny` prüft die CI. Kommt `pcap` mit einem neueren `windows-sys`, die Datei wieder entfernen.

**v0.5.4 (released 2026-11-25 unter Linux, Tag auf Commit `30c1929`; signierter Windows-Installer am 2026-11-26 hinzugefügt).**
Inhalt: der Aufbau unter dem Hex-Dump (`PLAN.md` 5.11) und die Graphen mit „Gesamt“ (5.10), Einzelheiten in den beiden Absätzen
unten. 0.5.3 war nur ein Test-Paket unter Linux, ohne Release.
Reihenfolge unter Windows (wie bei 0.5.2), **alle Schritte erledigt am 2026-11-26** (Ergebnisse jeweils am Ende des Schritts):
1. **Holen:** `git pull`, dann `git checkout v0.5.4` (der Installer muss zum Tag passen; am Ende `git checkout main`).
2. **Rust 1.99.1:** in jeder neuen PowerShell `$env:RUSTUP_TOOLCHAIN = '1.99.1'` (mit 1.100 stürzt der Helfer ab, oben); prüfen mit
   `rustc --version`. Ist 1.99.1 nicht mehr da: `rustup toolchain install 1.99.1 --profile minimal`.
3. **Bauen und testen:** `cargo build --release --workspace` (ohne Warnung) und `cargo test --workspace -j 4` (mit vollem `-j` ging
   einmal der Speicher aus). Unter Linux alle grün, 437 im Hauptprogramm (3 ignoriert). Sperrt Smart App Control Bau-Skripte:
   Abschnitt „Proc-Macro-DLLs“ weiter unten. Danach
   `dumpbin /dependents target\release\openpacketmon-capture.exe`: darf `vertdll.dll` nicht nennen.
   **Erledigt (rustc 1.99.1):** Release-Bau in 4 min 47 s ohne Warnung. Tests grün: 438 im Hauptprogramm (3 ignoriert; einer mehr als
   unter Linux, weil ein Test in `src/gui/tests.rs` nur unter Windows läuft), 6 MCP, 4 + 4 im Helfer, 2 im Live-Test (3 ignoriert),
   2 im Parser. Smart App Control sperrte beim Testen `pastey-….dll`, `pnet_macros-….dll` und `mcp-….exe`; nach Löschen und neuem
   Lauf grün (dritter Versuch). `openpacketmon-capture.exe` und `openpacketmon.exe` importieren die Sperrfunktionen aus
   `api-ms-win-core-synch-l1-2-0.dll`, keins nennt `vertdll.dll`.
4. **Von Hand prüfen** (Release-Fassung aus `target\release`): die Punkte unter „Aufbau“ (Schritt 2) und unter „Danach dazugekommen“
   (Graphen) unten. **Erledigt:** vom Nutzer geprüft, alles in Ordnung.
5. **Installer bauen und signieren** (Abschnitt 6.1): SimplySign Desktop anmelden, dann
   `powershell -ExecutionPolicy Bypass -File dev\build-installer.ps1 -CertSha1 5A5AE6506A7649F1FFBD9856FB22E63E39D98C17`
   → `target\installer\openpacketmon-0.5.4-setup.exe`; `signtool verify /pa /all` für Installer und beide Programme. Als Update über
   0.5.2 installieren und einmal starten.
   **Erledigt:** `openpacketmon-0.5.4-setup.exe`, 10 680 168 Bytes, SHA-256
   `e6121b18f33ef281a0005454eda111777ba7855db0ee99eb0c199b3eec53a8e2`; Installer und beide Programme signiert (Certum, SHA-256,
   RFC-3161-Zeitstempel), `signtool verify /pa /all` dreimal „Successfully verified“. Vom Nutzer als Update über 0.5.2 installiert und
   gestartet, ohne Probleme.
6. **Zum Release hinzufügen** (in Git Bash, Repo-Ordner, `gh` angemeldet): erst ohne `--publish` prüfen,
   `dev/release.sh --add-windows target/installer/openpacketmon-0.5.4-setup.exe`, dann mit `--publish`. Das Skript prüft Version im
   Dateinamen, Signatur und dass sich der Programmcode seit dem Tag nicht geändert hat, lädt hoch und schreibt `SHA256SUMS` neu.
   Danach im Release-Text den Absatz **Windows** ersetzen, Vorlage ist der Text von v0.5.2 (Windows 10 und 11, signiert durch Certum,
   Npcap nicht enthalten, „The program code is the same as for Linux at this tag.“), mit `openpacketmon-0.5.4-setup.exe`:
   `gh release edit v0.5.4 --notes-file <datei>` (vorher `gh release view v0.5.4 --json body -q .body > <datei>` und anpassen).
   **Erledigt:** Probelauf ohne `--publish` ohne Befund, dann hochgeladen; `SHA256SUMS` neu, alle drei Dateien nach dem Hochladen „OK“.
   Release-Text: Absatz **Windows** „(added on 2026-11-26)“ nach der Vorlage von v0.5.2.
7. **Doku:** Ergebnisse (Tests, Prüfsumme, Signatur, Update) hier eintragen, in `PLAN.md` oben „Stand“, 5.10 und 5.11, in `CLAUDE.md`
   und in der Zeile von `~/Claude/Projekte/CLAUDE.md` (falls auf dem Windows-Rechner vorhanden); committen und pushen auf Ansage.
   **Erledigt** (2026-11-26).

**Aufbau (Paketdiagramm, `PLAN.md` 5.11, umgesetzt 2026-11-25 unter Linux, unter Windows gebaut und geprüft 2026-11-26 in v0.5.4):** Auf der Seite Paket
steht unter dem Hex-Dump die Karte „Aufbau“ mit den Kopfzeilen jeder Schicht in Zeilen zu 32 Bit. Neu sind nur Rust-Code und Texte
(`src/view/diagram.rs`, `src/gui/pages/packet/diagram.rs`, Änderungen in `src/gui/pages/packet.rs`, `src/view/packets.rs`,
`src/gui/tests.rs`, `locales/*/app.ftl`); kein Windows-spezifischer Code, keine neue Abhängigkeit, `Cargo.lock` und
Version 0.5.4 (Release unter Linux 2026-11-25, mit den Graphen aus 5.10 unten). Vor dem Release kamen etherparse 0.21.1 und
url 2.5.9 dazu (neue RustSec-Meldungen, beide bauen mit Rust 1.99.1); `THIRD-PARTY-LICENSES.txt` ist dafür neu erzeugt. Verwendet werden nur Funktionen der Standardbibliothek, die es in 1.99
schon gibt (`Option::is_none_or`, `div_ceil`, `if let`-Ketten). Reihenfolge unter Windows:
1. (Ablauf für 0.5.4 oben unter „v0.5.4“.) `git pull`, `$env:RUSTUP_TOOLCHAIN = '1.99.1'`, dann `cargo build --release --workspace`
   (soll ohne Warnung bauen) und `cargo test --workspace -j 4`. Neue Tests: 10 in `view::diagram::tests`,
   `gui::pages::packet::diagram::tests::a_field_of_the_drawing_chooses_the_smallest_field_around_it` und der GUI-Test
   `gui::tests::the_structure_of_a_packet_marks_its_fields`.
   Prüfen, dass der Helfer richtig importiert: `dumpbin /dependents target\release\openpacketmon-capture.exe` ohne `vertdll.dll`.
2. Von Hand (Release-Fassung aus `target\release` oder nach einem Installer-Bau, Abschnitt 6): eine Aufzeichnung oder PCAP-Datei
   öffnen, ein Paket anklicken, rechts unter „Bytes“ die Karte „Aufbau“ ansehen (Linien scharf, Beschriftungen nicht abgeschnitten,
   hell und dunkel; DirectX 12 zeichnet unter Windows, sonst OpenGL), „Namen | Werte“ umschalten, ein Feld im Aufbau anklicken (markiert
   seine Bytes und links das Feld), ein Feld links anklicken (markiert die Felder im Aufbau), Tab und Enter auf den Feldern, Tooltip,
   Rechtsklick „Wert kopieren“. Auf Bildschirmen mit Skalierung 125 % und 150 % prüfen, ob die Rahmenlinien gleichmäßig dick sind.
3. Ergebnis hier und in `PLAN.md` 5.11 („Offen“) eintragen. Ein Installer nur auf Ansage des Nutzers (Version nennt er).

Danach dazugekommen (`PLAN.md` 5.10, 2026-11-25): die Graphen von Übersicht und Statistik mit „Gesamt“ als Fläche, durchgezogenen
Linien und anklickbarer Legende; ebenfalls nur Rust-Code (`src/gui/chart.rs`, `widgets::legend`, `theme.rs`) und ein Text. Von Hand
unter Windows: Graphen hell und dunkel ansehen, „Gesamt“, „Eingehend“, „Ausgehend“ in der Legende an- und abschalten (die Achse folgt),
Tab und Leertaste auf der Legende. Neue Tests: `gui::chart::tests::the_total_is_the_sum_and_the_axis_follows_the_series_shown`,
`gui::tests::the_legend_hides_a_series_of_its_own_chart`.

**0.5.1 und 0.5.2 (Test-Pakete 2026-11-12; v0.5.2 unter Linux released am 2026-11-12, signierter Windows-Installer am selben Tag hinzugefügt):** Promiscuous Mode (`PLAN.md` 5.8, ab 0.5.1); in 0.5.2 dazu der Knopf
„Aufzeichnung starten“ der Kopfleiste, der auf der Seite Aufzeichnung jetzt startet (`PLAN.md` 5.6). Am Monitoring-Port eines Netzwerk-TAPs zeigte
openpacketmon unter Linux und Windows nicht einmal die Hälfte dessen, was Wireshark zeigte, weil der Helfer den Adapter fest ohne
Promiscuous Mode öffnete. Seit 0.5.1 ist er eine Einstellung, standardmäßig an (Schalter unter der Adaptertabelle der Seite
Aufzeichnung); lehnt der Adapter ihn ab, öffnet der Helfer ohne ihn, und die laufende Aufzeichnung zeigt „aus (vom Adapter abgelehnt)“.
Unter Linux am TAP vom Nutzer bestätigt (2026-11-12). Windows-spezifischer Code ist nicht dazugekommen; unbekannt ist nur, wie Npcap
sich bei WLAN-Adaptern verhält. Reihenfolge unter Windows:
1. `git pull`, dann `git checkout v0.5.2` (der Installer muss zum Tag passen; danach `git checkout main`), dann `cargo build --release --workspace` und
   `cargo test --workspace` (Smart App Control: Abschnitt „Proc-Macro-DLLs“ unten, falls Bau-Skripte gesperrt werden). Neu sind die Tests
   der Option `--promisc` in `capture/src/main.rs`, des Felds `promiscuous` der Meldung `Ready` in `capture/src/lib.rs` und der
   Einstellung in `src/config/capture.rs`; der Live-Test auf dem Npcap-Loopback läuft weiter ohne Promiscuous Mode.
   **Erledigt (2026-11-12, Stand `b2e0ca9`, Programmcode gleich Tag `v0.5.2`), mit Rust 1.99.1** (mit 1.100 stürzt der Helfer ab, oben):
   Release-Bau ohne Warnung, alle Tests grün (424 im Hauptprogramm, 6 MCP, 4 + 4 im Helfer, 2 im Live-Test, 2 im Parser; die zwei
   ignorierten `the_imported_file_is_free_right_after_stopping` und `test_fetch_latest_release_from_github` einzeln grün). Der erste
   Testlauf mit `-j` voll brach wegen Speichermangels ab, mit `-j 4` ging es.
2. Installer bauen und signieren (Abschnitt 6.1): `powershell -ExecutionPolicy Bypass -File dev\build-installer.ps1 -CertSha1 …` →
   `target\installer\openpacketmon-<Version>-setup.exe` (Version aus `Cargo.toml`, zurzeit 0.5.2); als Update über 0.5.0 installieren.
   **Gebaut und signiert (2026-11-12, Rust 1.99.1):** `openpacketmon-0.5.2-setup.exe`, 10 653 200 Bytes, SHA-256
   `637e7c2e65f0667df2ca969e1a92974fdf2aecaeeaede4cfde564e49c012a248`; Installer und beide Programme `Valid` mit Zeitstempel von
   Certum, die signierten Programme starten unter Smart App Control, der Helfer importiert `api-ms-win-core-synch-l1-2-0.dll`.
   **Als Update über 0.5.0 installiert** (Nutzer, 2026-11-12).
3. Von Hand: (a) am TAP über den Ethernet-Adapter (auch USB-Ethernet): Haken „Promiscuous Mode“ gesetzt, in der laufenden Aufzeichnung
   steht „Promiscuous Mode: an“, Vergleich gleichzeitig mit Wireshark am selben Adapter; (b) auf dem WLAN-Adapter: Was zeigt die Zeile
   („an“ oder „aus (vom Adapter abgelehnt)“), und läuft die Aufzeichnung? (c) Haken aus → „aus“. Ergebnisse hier und in `PLAN.md` 5.8
   eintragen. **Offen:** Zurzeit ist kein TAP verfügbar; getestet wird, sobald wieder einer da ist (Nutzer, 2026-11-12).
4. v0.5.2 ist unter Linux released (2026-11-12). Den Installer auf Ansage des Nutzers hinzufügen:
   `dev/release.sh --add-windows target/installer/openpacketmon-0.5.2-setup.exe --publish` in Git Bash, danach in den Release-Notes
   den Windows-Absatz ersetzen (Vorlage: Release v0.5.0). Seit dem Tag `v0.5.2` ist kein Programmcode geändert worden.
   **Hochgeladen (Nutzer, 2026-11-12):** `--add-windows … --publish` hat `SHA256SUMS` neu geschrieben und alle drei Dateien nach dem
   Herunterladen bestätigt; der Windows-Absatz der Release-Notes ist ersetzt (ohne Aussage zum Update über 0.5.0, das noch nicht geprüft ist).

**v0.5.0 (2026-11-10):** Unter Linux released, der signierte Windows-Installer **am selben Tag hinzugefügt** (Schritt 3 unten). Vorher war der
Code von 0.5.0 (neue Oberfläche nach `PLAN.md` 5.6, VoIP nach 5.7) unter Windows noch nie gebaut oder getestet. Neue
Abhängigkeiten für Windows gibt es nicht: Ton (`rodio`) und Dateidialog (`rfd`) waren schon in 0.4.0, `openpacketmon.ico` ist neu
erzeugt, `openpacketmon.iss` hat nur die Signatur dazubekommen. Reihenfolge:
1. `git pull`, dann `cargo build --release --workspace` und `cargo test --workspace`. **Erledigt (2026-11-10, Stand `18bac7d`):**
   `cargo check --all-targets` und der Release-Bau ohne Warnung (rustc 1.99.1), alle Tests grün (422 im Hauptprogramm, 6 MCP, 4 + 4 im
   Helfer, 2 live auf dem Npcap-Loopback, 2 im Paket-Parser; übersprungen nur die gewollten); einzeln dazu auch
   `the_imported_file_is_free_right_after_stopping` (echte Helfer) und `test_fetch_latest_release_from_github`. Vorher sperrte Smart App
   Control Proc-Macro-DLLs (oben unter „Smart App Control“, „Proc-Macro-DLLs“); nach einmal Neu-Linken lief alles. Das fertige,
   unsignierte `target\release\openpacketmon.exe` sperrt Smart App Control beim Start; das Fenster also mit der signierten Fassung prüfen
   (`dev\build-installer.ps1 -CertSha1 …` signiert die Programme in `target\release` vor dem Verpacken).
2. Das Fenster kurz prüfen: neue Oberfläche, Statistik → Anrufe mit einer Aufnahme, Anhören (Ton über WASAPI), Speichern als WAV mit dem
   Dateidialog, Hinweis auf neue Versionen in der Statusleiste.
3. Installer bauen und signieren (Abschnitt 6.1), dann in Git Bash `dev/release.sh --add-windows
   target/installer/openpacketmon-0.5.0-setup.exe --publish`; danach die Release-Notes anpassen (`gh release edit v0.5.0 --notes-file …`,
   Windows-Absatz wie bei v0.4.0). **Gebaut und signiert (2026-11-10, Stand `18bac7d`):** `target\installer\openpacketmon-0.5.0-setup.exe`,
   10 646 952 Bytes, SHA-256 `3fe5fc71bd6def75f45f3ceab9400b3975e602e942166d74ce7896e913baf65e`; Programme und Installer von
   `signtool verify /pa /all` bestätigt, das signierte `target\release\openpacketmon.exe` startet unter Smart App Control (`--version`,
   `--list-adapters`). **Veröffentlicht (Nutzer, 2026-11-10):** mit `dev/release.sh --add-windows … --publish` zum Release `v0.5.0`
   hinzugefügt, `SHA256SUMS` jetzt mit drei Zeilen, alles wieder geladen und geprüft; Release-Notes mit Windows-Absatz statt des Verweises
   auf v0.4.0. Schritt 2 (Fenster von Hand) war bis dahin nicht bestätigt.

Muss dabei Programmcode geändert werden, passt der Installer nicht mehr zum Tag `v0.5.0` (`--add-windows` lässt seit dem Tag nur Änderungen
an `*.md`, `docs/`, `dev/`, `resources/packaging/` und `.github/` zu). Dann braucht es ein neues Release, etwa 0.5.1; die Version nennt der
Nutzer.

Die folgenden Absätze bis „Smart App Control“ sind **Verlauf** der ersten Schritte am 2026-11-02.

**Erster `cargo check --workspace` unter Windows (2026-11-02, Zweig `windows`):** Die Abhängigkeiten bauen, auch `aws-lc-sys`,
`ring` und `pcap` ohne CMake und NASM. Einziger Fehler war `libc::timeval` in `src/networking/types/capture_helper.rs`
(`suseconds_t` fehlt, Felder unter Windows 32-Bit `c_long`); behoben mit `as _`, danach grün. Übrig sind Warnungen über Code,
der nur unter Linux genutzt wird: `PIPE_BYTES`, `let mut cap` und (Clippy) ein unnötiger Rückgabewert in `capture/src/main.rs`,
`get_desc` in `src/networking/types/capture_context.rs`. **Behoben** (2026-11-02): `PIPE_BYTES` und das `mut` nur noch unter Linux,
`drop_rights` ohne Linux mit begründetem `allow(clippy::unnecessary_wraps)`, `get_desc` mit begründetem `allow(dead_code)`, bis die
Adapter unter Windows mit ihrer Beschreibung erscheinen (Tabelle in Abschnitt 4). `cargo clippy -- -D warnings` ist unter Windows grün,
der Helfer auch gegen `--target x86_64-unknown-linux-gnu` (mit `LIBPCAP_VER` gesetzt, nur Prüfung ohne Linken). `cargo build --workspace` linkt danach ohne weitere Fehler gegen `wpcap.lib`; `openpacketmon.exe --version`
läuft, `openpacketmon-capture.exe` startet (findet also `wpcap.dll`). Dass sich etwas bauen lässt, heißt nicht, dass es unter
Windows richtig läuft (Abschnitt 4). `cargo build --release` scheiterte zuerst an `redirect_stdout_stderr_to_file` (nur
`cfg(all(windows, not(debug_assertions)))`, Crate `gag` fehlt in `Cargo.toml`); behoben, siehe unten.

**Release-Fassung (2026-11-02):** Nach dem Entfernen von `redirect_stdout_stderr_to_file` baut `cargo build --release --workspace`
(`openpacketmon.exe` rund 26 MiB, Helfer 183 KiB). Geprüft: Beim Start ohne Terminal erscheint nur das Fenster „openpacketmon“, kein
Konsolenfenster; die 9 Helfer haben je einen Konsolen-Host ohne Fenster (`CREATE_NO_WINDOW`) und sind nach dem Beenden weg.
Icon und Versionsangaben (Produktname, Version 0.3.10) stehen in der `.exe`. `openpacketmon.exe mcp` antwortet über Pipes
(`initialize`, `tools/list`, `capture_status` mit der erwarteten Absage ohne offenes Fenster). Ausgaben von Kommandozeilen-Optionen
erscheinen nur, wenn die Ausgabe umgeleitet wird, etwa `openpacketmon.exe --list-adapters | Out-Host` in PowerShell.

**Erster Start des Fensters (2026-11-02, Debug-Fassung):** `openpacketmon.exe` öffnet das Fenster „openpacketmon“ (rund 370 MB
Arbeitsspeicher in der Debug-Fassung) und startet 9 Helfer für die Adapter-Vorschau; nach dem Beenden des Prozesses waren nach 3 s
keine Helfer mehr übrig. Nur 8 s gelaufen und hart beendet, also weder Bedienung noch Rückfrage beim Schließen noch Mitschnitt geprüft.

**Erster `cargo test --workspace` (2026-11-02):** 384 Tests bestanden, 2 gescheitert, 5 übersprungen (die schon unter Linux
übersprungenen; `capture/tests/live.rs` besteht nur, weil es ohne `unshare` gleich aufhört, prüft unter Windows also nichts).
- `mmdb::geo::tests::the_file_of_the_settings_comes_first`: `geo_dir` braucht `HOME`, das es unter PowerShell nicht gibt; erwartet,
  siehe `geo_dir` in Abschnitt 4. **Behoben:** `geo_dir` nimmt unter Windows `%LOCALAPPDATA%\openpacketmon\geo`. Die Pfade von
  `geoipupdate` (`/var/lib/GeoIP`) bleiben vorerst auch unter Windows in der Liste, ebenso der Hinweistext `settings-mmdb-hint`, der sie
  nennt; beides noch zu entscheiden (Abschnitt 4).
- `engine::packets::tests::packets_are_written_as_pcap`: löscht den Ordner, während `cap` die Datei noch offen hält; unter Windows
  lässt sich eine offene Datei nicht löschen (Fehler 32). **Behoben** mit `drop(cap)` vor `remove_dir_all`.
- Aus demselben Grund lassen weitere Tests ihre Ordner in `%TEMP%` liegen, ohne zu scheitern, weil sie mit `let _ =` aufräumen
  (`openpacketmon-test-*` aus `engine::tests`, `openpacketmon-gui-*`, `openpacketmon-mcp-*`, `openpacketmon-mcp-tools-*`); nach dem
  Lauf lassen sie sich löschen. **Ursache:** die Handle-Vererbung an den Mitschnitt-Helfer (Punkt „Helfer erbt offene Dateien“ in
  Abschnitt 4). Nebenbei gefunden: Die GUI-Tests löschten ihren Ordner `openpacketmon-gui-<pid>` nie (auch unter Linux nicht), und
  `engine::tests::pcap_import_fills_the_state` und `engine::packets::tests::packets_are_written_as_pcap` benutzten denselben Ordner
  `openpacketmon-test-<pid>`, obwohl sie gleichzeitig laufen können. **Behoben (2026-11-02):** Alle Tests räumen mit
  `engine::tests::remove_test_dir` auf (Wiederholung bis 10 s, sonst Fehler), jeder hat einen eigenen Ordner, und in Unit-Tests starten
  keine echten Helfer mehr (`capture_helper::tests::REAL_HELPERS`). Danach bleiben keine Ordner mehr in `%TEMP%`.
- Im zweiten Lauf zeigte sich `mcp::access::tests::turning_the_access_off_and_on_during_questions` (4 von 5 Läufen rot): Unter
  Windows wird eine Verbindung auf einen gerade geschlossenen Port von `127.0.0.1` nicht sofort abgewiesen, sondern hängt bis
  `CONNECT_TIMEOUT` (2 s); der Test wartete nach dem Umschalten nur 200 ms. **Behoben:** Er wartet jetzt bis zur ersten Antwort,
  höchstens 10 s. Im Programm heißt das nur: Nach dem Schließen des Fensters bekommt ein Assistent die Absage unter Windows 2 s später.
- Danach `cargo test --workspace` **grün** (386 bestanden, 5 übersprungen).
- `mcp::access::tests::a_flood_of_connections_passes_and_the_door_answers_again` scheiterte unter Windows in 2 von 8 Läufen mit
  `NotAvailable`: Windows weist bei voller Warteschlange sofort ab, statt die Verbindung warten zu lassen. Der Test lässt diese
  Antwort unter Windows zu (2026-11-02); geprüft wird weiter, dass die Tür danach wieder antwortet.
- Stand 2026-11-02 abends: 388 bestanden, 6 übersprungen, keine Testordner übrig.

**Smart App Control** (auf diesem Rechner an) blockiert ab und zu frisch gebaute, unsignierte Dateien aus `target\`, auch Testdateien
und Build-Skripte von Abhängigkeiten (beim ersten Release-Build `crc32fast`; Abhilfe: dessen Ordner unter `target\release\build\` löschen)
(„Eine Anwendungssteuerungsrichtlinie hat diese Datei blockiert“, Fehler 4551; Einträge im Ereignisprotokoll
`Microsoft-Windows-CodeIntegrity/Operational`, IDs 3033/3077). Es bewertet jede Datei einzeln; neu linken hilft (z. B. Zeitstempel von
`src/main.rs` setzen, dann erneut `cargo test`). Für den Installer heißt das: Bei Testern mit Smart App Control kann ein unsigniertes
Programm ganz blockiert sein, nicht nur von SmartScreen gewarnt (Abschnitt 6).
**Proc-Macro-DLLs (2026-11-10):** Auch die DLLs der Proc-Makros in `target\<profil>\deps\*.dll`, die rustc beim Übersetzen lädt, werden
geblockt, und zwar auch ältere, die vorher durchgelassen wurden (`windows_implement-….dll` vom 2026-11-02, beim signierten Bau am 2026-11-03
noch in Ordnung). Cargo meldet dann irreführend `error[E0463]: can't find crate for …` (etwa `accesskit_windows`, `wgpu`, `serde`,
`pnet_packet`), dazwischen manchmal `LoadLibraryExW failed … (os error 4551)`. Abhilfe: die Einträge mit ID 3033 seit dem Start des Baus
im Ereignisprotokoll lesen, genau diese DLLs löschen und neu bauen; der Linker schreibt sie dabei leicht anders, und Smart App Control
bewertet sie neu (2026-11-10: im Release `rmcp_macros`, `windows_implement`, im Debug-Profil `serde_derive`, `pnet_macros`; je ein zweiter
Lauf genügte). `cargo clean -p <crate>` für die Bibliothek, die „nicht gefunden“ wird, hilft nicht, gesperrt ist das Makro dahinter.
`cargo-deny.exe` (selbst gebaut, unsigniert) ist seit 2026-11-08 ganz gesperrt; `cargo deny` läuft in der CI.
**Rust 1.100 (2026-11-12):** Nach `rustup update` sperrte Smart App Control die neuen, unsignierten Werkzeuge beim ersten Start
(`cargo-clippy`, `cargo-fmt`, `rustdoc`); nach ein paar Sekunden bis zu einem Neustart liefen sie. Cargo 1.100 legt Build-Skripte und
Proc-Makros unter `target\<profil>\build\<crate>\<hash>\out\` ab (`build_script_build.exe`, `<makro>-<hash>.dll`); nach einem
Compilerwechsel ist alles neu und wird reihenweise gesperrt. Abhilfe wie oben, nur öfter: mit `cargo build --keep-going` alle
Sperren eines Laufs sammeln, die Dateien aus den 3033-Einträgen löschen, erneut bauen (Release-Bau: acht Läufe, Tests: zwei).
Am 2026-11-26 sperrte Smart App Control `rustdoc.exe`, `cargo-clippy`, `cargo-fmt` (und `cargo-deny`) von 1.100 wieder, dauerhaft
über mehrere Versuche; dieselben Werkzeuge von 1.99.1 liefen. Die Einträge 3033 erscheinen ein paar Sekunden nach dem Fehlschlag;
wer sie gleich danach liest, findet sie noch nicht.

**Feste Vorgaben:** Npcap wird **nie mitgeliefert**, der Nutzer installiert es selbst (proprietäre Lizenz). Wireshark-Code
bleibt tabu. Die Arbeitsregeln in `CLAUDE.md` gelten unverändert. Die Arbeit beginnt **vor dem ersten Release** (vorgezogen
2026-11-02, siehe Abschnitt 8); die MCP-Anbindung (`PLAN.md` 5.4) ist fertig, die Windows-Version enthält sie also. Seit der Umstellung auf egui
(`PLAN.md` 5.5) gibt es keinen Webserver und kein Webview mehr. Der Installer soll, wenn möglich, signiert
werden (Nutzer, 2026-10-30/31).

## 1. Was auf dem Windows-Rechner installiert sein muss

Vorgesehen sind Windows 10/11 x64. Auf dem eigenen Windows-Rechner (Windows 11 Pro) am 2026-11-02 eingerichtet; dort
ausprobiert sind `winget install Rustlang.Rustup` (rustup 1.29.2, rustc 1.99.1), `cargo install cargo-deny` und Npcap 1.90 mit
SDK 1.17. Git, GitHub CLI, Python 3.12 und Visual Studio waren schon vorhanden, die übrigen `winget`-Befehle sind also weiter Vorschläge.

| Was | Wofür | Installation |
|---|---|---|
| Git für Windows | Repo, außerdem Git Bash für `dev/*.sh` | `winget install Git.Git` |
| Visual Studio Build Tools mit „Desktop development with C++“ und Windows SDK | Linker und C-Compiler für Rust | `winget install Microsoft.VisualStudio.2022.BuildTools`, danach die Komponente im Visual Studio Installer wählen. Ein vorhandenes Visual Studio mit C++-Werkzeugen und Windows SDK genügt (auf dem Rechner: Visual Studio Community 2026, SDK 10.0.26100), dann keine Build Tools dazu |
| Rust (rustup, Toolchain `stable-x86_64-pc-windows-msvc`) | Bauen | `winget install Rustlang.Rustup`; legt die Toolchain gleich mit an. `%USERPROFILE%\.cargo\bin` steht erst in einem **neuen** Terminal im Pfad |
| Npcap | Mitschnitt zur Laufzeit, die Tests und der Build von `pcap` brauchen `wpcap.dll` | https://npcap.com/#download (`npcap-<version>.exe`, signiert von Nmap Software LLC). **Nicht über winget** zu haben, und die freie Ausgabe lässt sich nicht still installieren (`/S` nur bei Npcap OEM): Installer von Hand mit Administratorrechten durchklicken und **„Install Npcap in WinPcap API-compatible Mode“ anhaken**, sonst liegt `wpcap.dll` nur in `System32\Npcap` und nicht im Suchpfad. Prüfen: `Test-Path C:\Windows\System32\wpcap.dll` und `Get-Service npcap` |
| Npcap SDK | Linken gegen `wpcap.lib` | https://npcap.com/#download (`npcap-sdk-<version>.zip`, ohne veröffentlichte Prüfsumme), entpacken (auf dem Rechner nach `%USERPROFILE%\npcap-sdk`, braucht keine Administratorrechte), `Lib\x64` in die Benutzervariable `LIB` (Befehl in Abschnitt 3) |
| Python 3 | `dev/third-party-licenses.py`, `dev/update-services.py` | `winget install Python.Python.3.12` |
| GitHub CLI | Anmeldung, Repo, später Releases | `winget install GitHub.cli` |
| cargo-deny 0.20.2 | Lizenz- und Sicherheitsprüfung | `cargo install cargo-deny --locked --version 0.20.2` (baut einige Minuten) |
| Claude Code | Weiterarbeit | wie gewohnt |

Falls `aws-lc-sys` beim Bauen CMake oder NASM verlangt, beides nachinstallieren (`winget install Kitware.CMake`,
`winget install NASM.NASM`).

Für den Installer: **Inno Setup 6** (`winget install JRSoftware.InnoSetup --scope user`, landet in
`%LOCALAPPDATA%\Programs\Inno Setup 6`; auf dem Rechner 6.7.3). Lizenz: freie Nutzung für jeden Zweck, kommerzielle Nutzer werden um
einen Kauf gebeten, nicht verpflichtet.

**Zum Testen sinnvoll:** eine echte Netzwerkkarte, und für den Installationstest eine zweite, saubere Windows-Umgebung
(virtuelle Maschine), in der noch kein Npcap und kein Rust installiert ist.

## 2. Zugänge und Dateien

- **GitHub:** Das Repo `tomCSLK/openpacketmon` ist öffentlich (seit 2026-11-02); zum Pushen und für Releases `gh auth login` mit dem Konto `tomCSLK`.
- **Im Repo ist alles, was zum Bauen nötig ist.** Das gilt auch für die Icons bis 1024 px (`resources/packaging/linux/graphics/`).
- **Nur auf dem Linux-Laptop, zum Bauen nicht nötig:**
  - `CLAUDE.local.md` (nur Angaben zum Laptop),
  - `~/Claude/Projekte/CLAUDE.md` (Übersicht aller Projekte),
  - `~/Bilder/openpacketmon_*` (Original-Logos),
  - `../opennetmon` und `../design-system`,
  - `~/Dokumente/openpacketmon-history-bis-2026-10-29.bundle` (alte Historie),
  - der lokale Zweig `design-muster`.
- **Notizen von Claude Code** liegen nur auf dem Laptop. Die wichtigen Regeln stehen deshalb auch in `CLAUDE.md`
  (Arbeitsregeln) und `PLAN.md` 4.10 (Haltepunkt, seit 2026-11-02 aufgehoben).

## 3. Einrichten

In PowerShell, nach dem Installieren von Abschnitt 1:

```powershell
gh auth login
gh repo clone tomCSLK/openpacketmon
cd openpacketmon
# dorthin, wo das Npcap SDK entpackt wurde (auf dem eigenen Rechner %USERPROFILE%\npcap-sdk)
[Environment]::SetEnvironmentVariable("LIB", "$env:USERPROFILE\npcap-sdk\Lib\x64;" + [Environment]::GetEnvironmentVariable("LIB", "User"), "User")
# neues Terminal öffnen, dann:
cargo check --workspace
```

`.gitattributes` setzt für Textdateien `eol=lf`, die Zeilenenden bleiben also auch unter Windows richtig.

Die Arbeit gehört in einen eigenen Zweig (z. B. `windows`), bis sie unter Linux und Windows grün ist. Die Linux-Fassung muss
dabei unverändert weiter bauen; Windows-Code kommt hinter `#[cfg(windows)]`, Linux-Code hinter `#[cfg(unix)]`.

## 4. Was im Code zu tun ist

### Programm `openpacketmon`

| Stelle | Heute | Für Windows |
|---|---|---|
| `src/utils/formatted_strings.rs` `redirect_stdout_stderr_to_file` | nutzte die Crate `gag`, die nicht mehr in `Cargo.toml` steht, **baute im Release nicht** | **erledigt** (2026-11-02): Funktion entfernt, sie wurde nirgends aufgerufen. Ohne Konsole gehen Meldungen über `eprintln!` (z. B. `error_logger`) verloren; eine Log-Datei (`get_logs_file_path` gibt es noch) bei Bedarf später |
| Konsolenfenster | ging mit dem Fenster auf | **erledigt** (2026-11-02): `windows_subsystem = "windows"` in `src/main.rs`, nur in der Release-Fassung (die Debug-Fassung behält die Konsole für ihre Ausgaben). Die Helfer startet `capture_helper.rs` mit `CREATE_NO_WINDOW`, sonst bekäme jeder ein eigenes Konsolenfenster. **Folge:** In der Release-Fassung zeigen `--version`, `--help`, `--list-adapters`, `--config-path`, `--restore-default` und Fehler zu `--adapter` im Terminal nichts an (Abhilfe bräuchte `unsafe` mit `AttachConsole` oder ein zweites Programm; ohne `unsafe` ginge ein Dialog). `openpacketmon.exe mcp` ist nicht betroffen, es spricht über Pipes |
| Programm-Icon und Versionsangaben | fehlten | **erledigt** (2026-11-02): `dev/make-ico.py` setzt `resources/packaging/windows/openpacketmon.ico` aus den PNGs von 16 bis 256 px zusammen (unverändert als PNG eingebettet, ohne Bildbibliothek); `build.rs` bettet es mit `winresource` (MIT, nur Build-Abhängigkeit unter Windows) samt Produktname, Beschreibung und Version ein. Braucht `rc.exe` aus dem Windows SDK |
| `src/mmdb/geo.rs` `geo_dir` | `HOME`, `.local/share` (`HOME` fehlt unter Windows) | `%LOCALAPPDATA%\openpacketmon\geo` (**erledigt** 2026-11-02) |
| `src/mmdb/geo.rs` `geoipupdate_file` | `/var/lib/GeoIP/…` | unter Windows weglassen oder den Ordner von `geoipupdate` nehmen, Test anpassen |
| `src/networking/traffic_preview.rs`, `capture_context.rs` | aus Sniffnet, schon für Windows vorbereitet | prüfen |
| `capture/src/main.rs` (Helfer) | unter Linux nicht blockierender Adapter mit eigenem `poll`, Rechteabgabe, größere Pipe | außerhalb von Linux liest er blockierend mit dem Timeout von libpcap, die drei Funktionen `drop_rights`, `enlarge_pipe`, `wait_for_packets` tun dort nichts. **Geprüft** (2026-11-02, `captures_on_the_npcap_loopback_adapter` in `capture/tests/live.rs`): Unter Npcap kommt der Timeout auch ohne Pakete, eine Pause bleibt also nicht hängen. Pfad mit `.exe` löst `helper_path` schon auf |
| Adapterliste, `--adapter`, Aufzeichnungsseite | Namen wie `enp0s31f6` | **erledigt** (2026-11-02): Unter Windows heißen sie `\Device\NPF_{GUID}`. `MyDevice::display_name` zeigt dort die Beschreibung (Adapterliste, Übersicht, laufende Aufzeichnung, MCP `source_name`), intern bleibt der Name. `--adapter` und gespeicherte Einstellungen finden einen Adapter auch über seine Beschreibung (`MyDevice::is_called`, ohne Groß-/Kleinschreibung) |
| Start ohne Npcap | `wpcap.dll` wurde beim Laden gebraucht, ohne Npcap startete das Programm gar nicht | **erledigt** (2026-11-02): `build.rs` linkt `openpacketmon.exe` mit `/DELAYLOAD:wpcap.dll` (plus `delayimp.lib`); `src/npcap.rs` prüft vor dem Fenster, ob `%SystemRoot%\System32\wpcap.dll` da ist, sonst Dialog mit Angebot, `https://npcap.com/#download` zu öffnen, und Ende. Der Helfer lädt `wpcap.dll` normal, er startet nur, wenn Npcap da ist |
| C-Laufzeit | `VCRUNTIME140.dll` und `api-ms-win-crt-*` wurden gebraucht | **erledigt** (2026-11-02): `.cargo/config.toml` linkt sie für `x86_64-pc-windows-msvc` statisch (`+crt-static`), der Installer braucht kein Visual-C++-Paket. `dumpbin /dependents` zeigt nur noch Systembibliotheken und `wpcap.dll` |
| Sprache beim ersten Start | `language_of` liest `LC_ALL`, `LC_MESSAGES`, `LANG` | **erledigt** (2026-11-02): Unter Windows gibt es die Variablen meist nicht (nur Shells wie Git Bash setzen sie). Sind sie leer, nimmt `language_of` die Anzeigesprachen von Windows in der Reihenfolge des Benutzers (Crate `sys-locale` 0.3.2, MIT OR Apache-2.0, nur unter Windows, ohne weitere Abhängigkeiten). Geprüft: Npcap-Dialog ohne `LANG` auf Deutsch („Npcap fehlt“, Ja/Nein), Test `windows_names_the_languages_of_the_user`. Eine in den Einstellungen gewählte Sprache gilt weiter zuerst |
| Tests und echte Einstellungen | `tests/mcp.rs` setzt `HOME` und `XDG_CONFIG_HOME` auf einen Testordner | **offen** (gefunden 2026-11-02): `confy` fragt unter Windows den Ordner bei Windows selbst ab und beachtet die Variablen nicht. Die MCP-Integrationstests lesen dort also die echte `mcp-access.json`; läuft gleichzeitig ein Fenster mit eingeschaltetem Zugang, antwortet es den Tests, und ein Test scheitert (einmal beobachtet). Nur lesend, aber nicht abgeschottet |
| Latenzmessung (`surge-ping`) | unter Linux unprivilegiert | ICMP-Sockets ohne Adminrechte gibt es unter Windows vermutlich nicht: prüfen, sonst Hinweis in der Oberfläche |
| Programme je Verbindung (`listeners`) | hat einen Windows-Teil | prüfen, auch die Kürzung auf 15 Zeichen in unserem Code (betrifft nur Linux) |
| Doku-Texte | „Linux“, `setcap`, `systemctl`, `/usr/share/doc/…` | Oberfläche und README prüfen |
| `src/config/export_pcap.rs` | Standardordner aus `HOME` | `HOME` fehlt unter Windows: `USERPROFILE` bzw. den Dokumente-Ordner nehmen |
| `src/mcp/access.rs` `access_path`, Schreiben von `mcp-access.json` | Rechte `0600` nur unter `#[cfg(unix)]` | Unter Windows erben Dateien in `%APPDATA%` normalerweise die Rechte des Benutzerprofils (Benutzer, SYSTEM, Administratoren). **Geprüft** (2026-11-02, `icacls`): nur SYSTEM, Administratoren und der Benutzer, keine Änderung nötig (Abschnitt 5 Punkt 9). Der gegenseitige Nachweis (HMAC, `src/mcp/protocol.rs`) schützt zusätzlich, der Token geht nie über die Leitung |
| `src/mcp/` Tür auf `127.0.0.1` | unter Linux erreichbar für alle lokalen Benutzer, abgesichert durch den Nachweis | gleich; prüfen, ob die Windows-Firewall beim Lauschen auf `127.0.0.1` nachfragt (sollte sie nicht) |
| Adapter ohne IP-Verkehr (`TrafficPreview::no_ip`, `CaptureError::NoIp`, 2026-11-02) | Bluetooth, NFLOG, NFQUEUE grau | unter Npcap prüfen, welche Adapter einen nicht unterstützten Link-Typ melden (z. B. Bluetooth, WAN Miniport) |

Das Programm-Icon bettet `build.rs` mit `winresource` ein, wie bei Sniffnet, aber mit eigenem `.ico` (nicht das `sniffnet.ico` des
Originals); siehe Tabelle. Der Helfer `openpacketmon-capture.exe` hat kein Icon, er läuft ohne Fenster.

### Fenster (`src/gui/`)

egui, wgpu und `rfd` laufen unter Windows, der Code dort ist bisher aber nur unter Linux gelaufen. Zu prüfen: Dateidialoge, Ton (`rodio` nutzt dort WASAPI statt ALSA),
`LANG`-Abfrage in `language_of` und Verhalten beim Schließen. Die Konsole ist erledigt (Tabelle oben).

**Grafikschnittstelle (2026-11-02):** Mit den Vorgaben von egui nahm wgpu unter Windows Vulkan, und das Fenster blinkte, sobald die
Maus darüber fuhr (Intel Arc Graphics, Treiber 32.0.101.9150). Vom Nutzer verglichen mit `WGPU_BACKEND`: Nur Vulkan blinkt, DirectX 12
und OpenGL nicht. Seitdem gibt `wgpu_options` in `src/gui/mod.rs` unter Windows DirectX 12 vor, sonst OpenGL; Vulkan nicht mehr.
`WGPU_BACKEND` (`dx12`, `vulkan`, `gl`) entscheidet weiter, wenn es gesetzt ist, etwa zur Fehlersuche bei Testern. Linux unverändert.
Geprüft: Die Release-Fassung lädt `d3d12.dll`, nicht `vulkan-1.dll`.

Die Trennung der Rechte bleibt: Unter Linux hat nur der Helfer `openpacketmon-capture` die Mitschnittrechte und gibt sie nach dem
Öffnen des Adapters ab, das Programm läuft ohne. Unter Windows entscheidet die Installation von Npcap, ob normale Benutzer
mitschneiden dürfen oder nur Administratoren. Das Programm soll nie als Administrator laufen müssen.

### Helfer erbt offene Dateien (gefunden 2026-11-02, gelöst mit „Stop wartet“)

libpcap öffnet PCAP-Dateien unter Windows mit `fopen` der C-Laufzeit, solche Handles sind **vererbbar**. Rust startet Kindprozesse
unter Windows mit Handle-Vererbung (für die Pipes), also erbt jeder Helfer alle in dem Moment offenen vererbbaren Handles. Nach
`Engine::stop` startet die Adapter-Vorschau sofort einen `openpacketmon-capture.exe` je Adapter, während der Import-Thread die Datei
noch offen hält (`parse_packets` wartet nach dem Dateiende einige Sekunden auf Namensauflösungen und prüft dabei nicht, ob gestoppt
wurde). Folge: **Nach dem Stoppen eines PCAP-Imports bleibt die Datei gesperrt** (Löschen, Umbenennen, Überschreiben), bis ein neuer
Mitschnitt beginnt oder das Programm schließt; der Helfer bekommt Handles, die ihn nichts angehen. Nachgewiesen mit
`pcap_import_fills_the_state`: Die Datei blieb über 60 s gesperrt; 0,2 s nach dem Beenden der Helfer ließ sie sich löschen. Gleiches
droht der beim Mitschnitt geschriebenen PCAP-Datei.

Mögliche Lösungen (Nutzer, 2026-11-02: erst notieren; danach entschieden: **Stop wartet**, ohne `unsafe`):
- **Nur die Pipes vererben:** Helfer über `CreateProcessW` mit `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` starten. Behebt die Ursache
  grundsätzlich, braucht aber `unsafe` (Workspace hat `unsafe_code = "forbid"`, laut `PLAN.md` auch für den Helfer), etwa in einer
  kleinen eigenen Crate nur für Windows. `windows-sys` 0.61 steckt schon im Lockfile. Rusts sichere Fassung
  (`CommandExt::spawn_with_attributes`) ist in 1.99 noch unstabil (`windows_process_extensions_raw_attribute`).
- **Stop wartet auf den Import:** `parse_packets` bricht das Warten auf Namensauflösungen beim Stoppen ab, `Engine::stop` startet die
  Vorschau erst, wenn der Mitschnitt-Thread seine Dateien geschlossen hat. Ohne `unsafe`, deckt aber nur diesen Ablauf ab.

**Umgesetzt (2026-11-02):** `spawn_capture_thread` gibt einen `CaptureEnded`-Empfänger zurück, dessen Sender im Mitschnitt-Thread
und im Thread von `packet_stream` lebt; er meldet sich, sobald beide beendet sind und ihre Dateien geschlossen haben. `packet_stream`
hört nach dem Dateiende auf, und das Warten auf Namensauflösungen in `parse_packets` endet, sobald gestoppt wurde (prüft alle 100 ms).
`Engine::stop` wartet darauf bis zu 2 s (`CAPTURE_END_TIMEOUT`), erst dann startet die Vorschau ihre Helfer. Geprüft mit dem
ignorierten Test `engine::tests::the_imported_file_is_free_right_after_stopping` (startet echte Helfer, Stopp mitten im Lesen und nach
dem Dateiende; allein laufen lassen: `cargo test --bin openpacketmon the_imported_file -- --ignored`): ohne die Änderung „still locked“
(Fehler 32), mit ihr grün. Die Tests räumen jetzt auf (Abschnitt oben). **Grenze:** Andere offene vererbbare Handles (etwa eine PCAP-Datei,
die gerade beim Mitschnitt geschrieben wird) erbt ein Helfer weiterhin, wenn er in dem Moment startet; die grundsätzliche Lösung bleibt
die Handle-Liste mit `unsafe`, falls das einmal stört.

### Was es unter Windows nicht gibt

- **`setcap` und `postinst`:** Das übernimmt Npcap.
- **`.deb`:** ersetzt durch einen Installer (Abschnitt 6).

## 5. Was unter Windows getestet werden muss

1. `cargo test --workspace`: **erledigt** (2026-11-02, grün, Einzelheiten oben). `capture/tests/live.rs` prüft unter Windows den
   Helfer auf `\Device\NPF_Loopback` (`captures_on_the_npcap_loopback_adapter`, mit Wachhund, der den Helfer nach 60 s beendet).
2. Start ohne Npcap: **erledigt** (2026-11-02): verzögertes Laden von `wpcap.dll` und Dialog (Tabelle in Abschnitt 4). Geprüft mit
   einem falschen `SystemRoot`: Dialog „Npcap is missing“ mit Ja/Nein, kein Fenster, keine Helfer. Ohne echtes Deinstallieren von Npcap
   nicht geprüft; das gehört zum Test auf einem sauberen System (Punkt 8).
3. Mitschnitt auf WLAN, Ethernet und dem Npcap-Loopback-Adapter, jeweils als normaler Benutzer und als Administrator. Der Helfer
   allein ist auf dem Loopback-Adapter geprüft (Punkt 1, Link-Typ 0 = Null/Loopback); im Fenster noch nicht. Seit 0.5.1 dazu der
   Promiscuous Mode (oben unter „0.5.1 und 0.5.2“, Schritt 3): an einem TAP oder Spiegel-Port gegen Wireshark, und ob Npcap ihn auf WLAN ablehnt.
4. Zerleger und Paketliste: Link-Typen unter Windows (kein „Linux cooked capture“), TCP-Analyse mit Offloading (große
   Segmente).
5. Programme je Verbindung, Latenzmessung, Geodaten-Download, Benachrichtigungen mit Ton, PCAP-Download und -Import.
6. IPFIX-Collector: Die Windows-Firewall fragt nach, weil er auf `0.0.0.0:4739` lauscht. Die Oberfläche auf `127.0.0.1` löst
   keine Nachfrage aus.
7. Sicherheit: Der Sicherheitstest aus `PLAN.md` 4.8 für die geänderten Stellen, vor allem die Rechte des Helfers.
8. Sauberes System: Installer, Deinstallation, Update über eine ältere Version. Update 0.4.0 → 0.5.0 auf dem Rechner des Nutzers
   reibungslos (2026-11-10, kein sauberes System).
9. MCP-Anbindung (`PLAN.md` 5.4): `openpacketmon.exe mcp` mit Claude Code unter Windows. Dabei prüfen, dass nur der Benutzer `mcp-access.json` im
   Ordner der Einstellungen lesen kann: Die Rechte `0600` setzt der Code nur unter Unix. **Geprüft** (2026-11-02, installierte Fassung
   aus dem Installer, Mitschnitt auf einem USB-Ethernet-Adapter, Zugang im Fenster eingeschaltet): Über `openpacketmon.exe mcp` antworten
   `capture_status` (Adapter mit Beschreibung), `overview` (Hosts mit Geodaten, Programme wie `chrome.exe`), `statistics` (Protokolle,
   Befunde, TCP-Handshake-Zeiten), `connections`, `packets` mit Filtern (`dns`, `tls.sni`) und `packet_detail`; `follow_stream` und
   `packet_bytes` lehnen ohne „Paketinhalte erlauben“ ab wie vorgesehen. `mcp-access.json` in `%APPDATA%\openpacketmon\config` erbt
   die Rechte des Profils: nur SYSTEM, Administratoren und der Benutzer selbst (`icacls`), also wie `0600` unter Linux, wo root ebenfalls
   lesen kann; keine Änderung nötig. **Mit „Paketinhalte erlauben“** (gleich danach): eigene HTTP-Anfrage an `example.com` mit
   erfundenem Cookie, `Authorization: Bearer …` und Token in der URL-Query. Liste zeigt `GET /test?[hidden]`; `follow_stream` (Text und
   Hex), `packet_detail` und `packet_bytes` liefern die Anfrage mit `x` statt der Werte (`Cookie: xxx…`, `Authorization: xxxxxx xxx…`,
   `/test?xxx…`), die Geheimnisse kommen weder als Text noch als Hex-Bytes vor; die Antwort des Servers kommt vollständig. Mit echtem
   Claude Code als Client unter Windows noch nicht.

## 6. Installer und Release

**Entschieden (Nutzer, 2026-11-02):** Die Tester bekommen **gleich einen Installer**, zunächst **unsigniert** (SmartScreen warnt
dann; „Weitere Informationen → Trotzdem ausführen“). Bis zum 2026-11-02 bekamen Tester nur die Installer-Datei
(Haltepunkt aus `PLAN.md` 4.10); seitdem ist das Repo öffentlich, ein Release mit Installer folgt. Der
Installer nennt Npcap und dessen Download, enthält es aber nicht. Die kostenlose Npcap-Lizenz erlaubt den privaten Einsatz
auf bis zu fünf Rechnern; beim Weitergeben an Tester darauf hinweisen.

**Gewählt (Nutzer, 2026-11-02): Inno Setup** (eine `.exe`, einfacher als WiX). Umgesetzt:
- `resources/packaging/windows/openpacketmon.iss`: feste `AppId`, Deutsch und Englisch, **standardmäßig nur für den aktuellen
  Benutzer** ohne Administratorrechte (`PrivilegesRequired=lowest`), wahlweise für alle (Frage am Anfang). Installiert beide `.exe`,
  `LICENSE-MIT.txt`, `LICENSE-APACHE.txt`, `NOTICE.txt` und `THIRD-PARTY-LICENSES.txt`, legt einen Startmenü-Eintrag an und auf Wunsch ein
  Desktop-Symbol. Fehlt `{sys}\wpcap.dll`, zeigt eine eigene Seite den Hinweis auf Npcap mit einem Knopf zur Downloadseite, und der
  Haken „openpacketmon starten“ entfällt. Beim Deinstallieren bleiben die Einstellungen in `%APPDATA%\openpacketmon`.
- `dev/build-installer.ps1`: liest die Version aus `Cargo.toml` (muss gleich `capture/Cargo.toml` sein), baut mit
  `cargo build --release --locked --workspace`, prüft `THIRD-PARTY-LICENSES.txt`, ruft `ISCC.exe` und gibt Pfad und SHA-256 von
  `target\installer\openpacketmon-<version>-setup.exe` aus. Aufruf: `powershell -ExecutionPolicy Bypass -File dev\build-installer.ps1`.
  Die Version nennt der Nutzer, wie beim `.deb`.
- Lokal geprüft (2026-11-02, Installer mit der unveränderten Version 0.3.10, nur zum Testen): stille Installation mit `/CURRENTUSER`
  in einen Testordner, Dateien, Startmenü-Eintrag und Eintrag unter „Installierte Apps“ (openpacketmon 0.3.10) da, Programm startet
  aus dem Installationsordner; stille Deinstallation entfernt Ordner, Eintrag und Startmenü, die Einstellungen bleiben.
  **Noch nicht** auf einem sauberen System (Abschnitt 5 Punkt 8; in der Windows-Sandbox bisher nur stille Installation und
  Signaturen, 6.1) und nicht von Hand durchgeklickt.
- **Erste Tester-Fassung 0.3.11** (2026-11-02, Version vom Nutzer): `target\installer\openpacketmon-0.3.11-setup.exe`, 10 179 802 Bytes,
  SHA-256 `d36c0f589da73f98d57dd12f7431deb973f45a4916280799af2ed17174753b0e`, unsigniert. Weitergabe nur als Datei (damals galt der Haltepunkt 4.10).
- `docs/windows-tester.md`: Anleitung für Tester (Npcap mit WinPcap-Modus, Smart App Control, SmartScreen, was ausprobieren,
  Rückmeldung, Deinstallation).

- Sniffnet baute ein MSI mit WiX: `resources/packaging/windows/setup.wxs`, `EULA.rtf` und Grafiken im Original bei Commit
  `ab4bf739d464` (bei uns entfernt, siehe `PLAN.md` Phase 2). Wird davon etwas übernommen, gilt die Kennzeichnungspflicht aus
  `CLAUDE.md`, und Sniffnet-Logo, -Grafiken und -Namen müssen raus.
- Der Installer darf Npcap nicht enthalten, er nennt nur den Download.
- **Code-Signatur:** Der Installer soll, wenn möglich, signiert werden (Nutzer, 2026-10-30); ohne Signatur warnt Windows
  SmartScreen, und **Smart App Control blockiert ihn ganz**. Die Tester haben Smart App Control an (Nutzer, 2026-11-02), können
  0.3.11 also nicht installieren. Die Wege und der Stand stehen in Abschnitt 6.1.
- `dev/release.sh` nimmt seit 2026-11-03 den signierten Installer mit (Abschnitt 6.1, „Release“); gebaut und signiert wird er
  weiter hier mit `dev\build-installer.ps1`.
- Die Update-Prüfung vergleicht nur Versionsnummern. Der Hinweis muss unter Windows auf den Installer zeigen. Mit der neuen Oberfläche
  öffnet er unter Windows immer die Release-Seite (den geplanten Launcher gibt es nur unter Linux; `PLAN.md` 5.6).
- `THIRD-PARTY-LICENSES.txt` enthält jetzt auch die Windows-Crates, siehe Abschnitt 7.

### 6.1 Code-Signatur

Recherche vom 2026-10-30, ergänzt 2026-11-02; vor der Umsetzung erneut prüfen. Auch mit Signatur kann SmartScreen anfangs warnen,
bis der Installer genug Reputation gesammelt hat. Smart App Control dagegen lässt ein Programm mit gültiger Signatur einer
vertrauenswürdigen Zertifizierungsstelle laufen.

**Stand (2026-11-03):** Signiert wird mit **Certum Open Source Code Signing in the Cloud**, gültig bis 2027-11-03 (unten „Zertifikat“);
vor Ablauf verlängern, dafür gelten wieder die Bedingungen in der Tabelle. Anlass war Smart App Control bei den Testern, das den
unsignierten Installer blockierte (2026-11-02); dafür hat der Nutzer das Repo öffentlich geschaltet. Ein normales OV-Zertifikat ist dem
Nutzer **zu teuer** für Open-Source-Software. SignPath wurde nicht beantragt.

| Weg | Für uns | Bedingungen und Haken |
|---|---|---|
| **SignPath Foundation** (kostenlos für Open Source, https://signpath.org/terms.html) | **nicht beantragt** (Certum genügt) | Verlangt ein schon veröffentlichtes, zuerst unsigniertes Windows-Release, den Build in GitHub Actions, keine „Hacking-Werkzeuge“ (Ablehnung bei einem Mitschnitt-Programm möglich, ohne Einspruch), eine „Code signing policy“ auf der Website; im Zertifikat steht „SignPath Foundation“ |
| **Certum Open Source Code Signing** (https://shop.certum.eu/code-signing.html) | **gewählt, aktiv seit 2026-11-03** | Ab 49 € (Cloud-Signatur SimplySign) oder 69 € (mit Karte und Leser), nur für Privatpersonen, im Zertifikat steht „Open Source Developer“. Certum verlangt die Adresse eines öffentlich auffindbaren Projekts, das die Verbindung zum Antragsteller zeigt, und stellt sonst nichts aus (https://www.support.certum.eu/en/required-documents/). Gültig höchstens 459 Tage **Geprüft 2026-11-02** (Shop und https://support.certum.eu/en/code-signing-required-documents/, Stand 2026-06-18): Cloud 49 €, Satz mit Karte und Leser 69 €, nur Aktivierungscode für eigene Karte 25 €; nur für natürliche Personen, im Zertifikat Name mit „Open Source Developer“, Organisation „Open Source Developer“; Identität automatisch online, per Notar, Registrierungsstelle oder Fotos mit Ausweis (beide Seiten); dazu eine **Versorgerrechnung** (Strom, Gas, Wasser, Telefon) auf den eigenen Namen und die Projektadresse, aus der die Verbindung zum Antragsteller klar hervorgeht; Unterlagen per Upload im Certum-Konto. Cloud: SimplySign-App (Android/iOS) für Zugangscodes, SimplySign Desktop, höchstens 5000 Signaturen im Monat; laut Shop auch Signieren mit Werkzeugen unter Linux/macOS. Bei kommerziellem Vertrieb wird das Zertifikat widerrufen. Die Produktseite der Cloud-Variante zeigte beim Abruf „Product is out of stock“, die Seitendaten aber „in stock“: im Shop prüfen |
| **OV-Zertifikat** einer Zertifizierungsstelle | **abgelehnt** (Nutzer, 2026-11-02: zu teuer) | Etwa Certum Standard 169 € mit Karte, 209 € in der Cloud, jährlich |
| **Azure Artifact Signing** (früher Trusted Signing) | **kommt nicht infrage** | Laut Microsoft-Quickstart (https://learn.microsoft.com/azure/artifact-signing/quickstart) für Einzelentwickler nur in USA und Kanada, Organisationen auch in der EU. Ab 9,99 $ im Monat, braucht ein bezahltes Azure-Abo |
| **Microsoft Store** (versteckter Eintrag, MSIX) | nicht weiter verfolgt | Microsoft signiert das Paket, verlangt aber Umbau auf MSIX und eine Prüfung im Store; ein Store-Eintrag ist schon eine Form der Veröffentlichung (Haltepunkt) |

Smart App Control bei den Testern auszuschalten, ist kein Ausweg: Seit dem April-Update 2026 lässt es sich ohne Zurücksetzen von
Windows wieder einschalten, nach KB5127648 (Oktober 2026) bleibt der Schalter bei manchen aber ausgegraut; und wieder
eingeschaltet blockiert es das Programm trotzdem.

**Zertifikat (2026-11-03):** Certum „Open Source Code Signing in the Cloud“ ausgestellt und aktiviert, `CN=Open Source Developer
<Name>`, ausgestellt von „Certum Code Signing 2021 CA“, RSA 3072, gültig bis 2027-11-03, Fingerabdruck
`5A5AE6506A7649F1FFBD9856FB22E63E39D98C17`. Die Zertifikatsdateien (`.cer`, `.pem`) enthalten nur den öffentlichen Teil und gehören
nicht ins Repo; der Schlüssel bleibt bei Certum.

**Erster signierter Bau (2026-11-03):** `openpacketmon-0.4.0-setup.exe` mit der Version aus `Cargo.toml` (0.4.0, schon als Linux-Release
veröffentlicht), SHA-256 `cea6950721d2c2e9ab68d4307aa602f2ebfd78a12db541d765762b3ebf3b00cf`. `signtool verify /pa /all` bestätigt
`openpacketmon.exe`, `openpacketmon-capture.exe` und den Installer (SHA-256, Zeitstempel RFC 3161). Der Deinstaller wird von Inno
Setup im Installer signiert und lässt sich erst nach einer Installation prüfen; das steht noch aus, ebenso der Test bei einem Tester
mit Smart App Control. **Test bestanden (Nutzer, 2026-11-03).** Am selben Tag zum bestehenden Release `v0.4.0` hinzugefügt
(dazu neue `SHA256SUMS`, Release-Text mit Abschnitt Windows). Der Programmcode ist derselbe wie beim Tag `v0.4.0`; danach haben sich
nur `dev\build-installer.ps1` und `openpacketmon.iss` (Signatur) geändert.

**Signieren im Skript (vorbereitet 2026-11-02, mit dem Zertifikat am 2026-11-03 geprüft):** `dev\build-installer.ps1 -CertSha1 <Fingerabdruck>`
(oder Variable `OPENPACKETMON_SIGN_SHA1`) signiert `openpacketmon.exe` und `openpacketmon-capture.exe` vor dem Verpacken, Inno Setup
signiert Installer und Deinstaller (`#ifdef Sign` in `openpacketmon.iss`: `SignTool=openpacketmon`, `SignedUninstaller=yes`, der
Befehl kommt als `/Sopenpacketmon=…` von ISCC). Befehl wie in Certums Anleitung „Code Signing in the Cloud – Using Signtool“:
`signtool sign /sha1 <Fingerabdruck> /tr http://time.certum.pl /td sha256 /fd sha256`; danach `signtool verify /pa /all` für alle drei
Dateien. Das Skript sucht `signtool.exe` im `PATH` oder im neuesten Windows SDK (`%ProgramFiles(x86)%\Windows Kits\10\bin\<Version>\x64`)
und hält an, wenn das Zertifikat nicht im Speicher des Benutzers (`Cert:\CurrentUser\My`) liegt oder abgelaufen ist. Ohne
Fingerabdruck bleibt alles unsigniert, mit Hinweis am Ende.

Einrichten auf dem Windows-Rechner (so beim ersten Mal am 2026-11-03 durchlaufen):
1. Aktivieren: Certum schickt eine E-Mail mit Link; auf der Seite dahinter den Aktivierungscode aus dem Certum-Konto eingeben, dann
   erscheint ein QR-Code. In der SimplySign-App auf dem Handy **„Andere Aktivierungsmethoden“ → „QR-Code scannen“** wählen (nicht
   „Zugang wiederherstellen“, das endet mit „invalid token“) und als Modus „Signieren und Codes erzeugen“ nehmen.
   SimplySign Desktop installieren, dann über das Symbol im Infobereich „Connect to SimplySign“: E-Mail-Adresse des Certum-Kontos
   und ein Code aus der App. Erst danach erscheint das Zertifikat mit privatem Schlüssel im Zertifikatspeicher des Benutzers; vorher
   läuft SimplySign Desktop zwar, aber ohne Zertifikat. Nach einer Weile meldet es sich ab, dann mit neuem Code wieder anmelden.
2. Fingerabdruck ablesen: `Get-ChildItem Cert:\CurrentUser\My | Where-Object Subject -like '*Open Source Developer*' | Format-List Subject, Thumbprint, NotAfter`.
3. `signtool` vorhanden? Kommt mit dem Windows SDK (Visual Studio „Desktopentwicklung mit C++“), sonst
   `winget install Microsoft.WindowsSDK.10.0.26100`.
4. `powershell -ExecutionPolicy Bypass -File dev\build-installer.ps1 -CertSha1 <Fingerabdruck>`; SimplySign Desktop muss dabei
   angemeldet sein.
5. Prüfen: Eigenschaften → Digitale Signaturen beim Installer, beim installierten `openpacketmon.exe` und beim Deinstaller; dann
   bei einem Tester mit Smart App Control installieren. Dabei auch prüfen, ob Smart App Control die Datei durchlässt, die der
   Inno-Installer beim Start in den Temp-Ordner entpackt.

**Deinstaller in der Windows-Sandbox geprüft (2026-11-03):** Der veröffentlichte `openpacketmon-0.4.0-setup.exe` wurde in einer frischen
Windows-Sandbox still installiert (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER`, Exitcode 0, kein Neustart nötig), danach
`Get-AuthenticodeSignature` auf Installer und installierte Dateien. Installer, `openpacketmon.exe`, `openpacketmon-capture.exe` und
`unins000.exe` (alle unter `%LOCALAPPDATA%\Programs\openpacketmon`): „Valid“, Signierer „Open Source Developer Thomas Waldemar
Cieslik“, Aussteller „Certum Code Signing 2021 CA“, Zeitstempel „Certum Timestamp 2026“. Die Sandbox muss der Nutzer einmal
einschalten (Windows-Feature „Windows-Sandbox“, Administrator und Neustart); danach genügt eine `.wsb`-Datei mit dem Installer in
einem nur lesbaren und einem beschreibbaren Ordner und einem Prüfskript als `LogonCommand`. Nicht geprüft: Deinstallation,
Update über eine ältere Version, Start ohne Npcap (Abschnitt 5 Punkt 8).

**Release (2026-11-03):** Den Installer baut und signiert der Windows-Rechner, das `.deb` der Linux-Rechner. `dev/release.sh` hat dafür zwei Wege:
- `dev/release.sh --add-windows target/installer/openpacketmon-X.Y.Z-setup.exe --publish` in Git Bash hier, **nachdem** das Release
  unter Linux erstellt ist: baut nichts, prüft Dateiname (Version aus `Cargo.toml`), Signatur (`signtool verify /pa /all`) und dass sich
  seit dem Tag nur Doku, `dev/`, `resources/packaging/` und `.github/` geändert haben; dann Installer hoch, `SHA256SUMS` um seine
  Zeile ergänzt und ersetzt, alles wieder geladen und gegen `SHA256SUMS` geprüft. Ohne `--publish` nur die Prüfungen. Den Release-Text
  um Windows ergänzen (`gh release edit vX.Y.Z --notes-file …`). Geprüft 2026-11-03 ohne `--publish` an `v0.4.0`, auch mit falscher
  Version und mit unsignierter Datei (beide abgewiesen).
- `dev/release.sh --windows openpacketmon-X.Y.Z-setup.exe --publish --notes …` unter Linux, wenn der Installer vorher dorthin kopiert
  wurde: kommt mit ins neue Release und in `SHA256SUMS`; die Signatur prüft dort `osslsigncode` (`sudo apt install osslsigncode`).
  Noch nicht ausprobiert. Dass der Installer aus demselben Commit gebaut ist, prüft das Skript in diesem Weg nicht.

## 7. Prüfwerkzeuge und CI

- `deny.toml`: **erledigt** (2026-11-02): `targets` um `x86_64-pc-windows-msvc` ergänzt, `BSL-1.0` erlaubt (nur `clipboard-win` und
  `error-code`, die Zwischenablage von egui unter Windows).
- `dev/third-party-licenses.py`: läuft auch unter Windows und schreibt dort dieselbe Datei (Pfade mit `/`, Zeilenenden LF).
  **Erledigt** (2026-11-02): **eine gemeinsame Liste** für Linux und Windows (`TARGETS`, Vereinigung beider Abhängigkeitsbäume, 482
  statt 452 Crates), mit Hinweisen, dass Npcap nicht beiliegt und die C-Laufzeit von Microsoft unter Windows statisch gelinkt ist.
  `winresource` steht nicht darin: Es ist nur Build-Abhängigkeit unter Windows und wird nicht ins Programm übersetzt.
- `dev/*.sh` laufen in Git Bash. `dev/build-deb.sh` und `dev/release.sh` sind für Linux gedacht; nur `dev/release.sh --add-windows` läuft auch hier.
- `.github/workflows/ci.yml`: einen Job auf `windows-latest` ergänzen, mit Npcap SDK (Sniffnet lädt `npcap-sdk-1.16.zip` von
  npcap.com und setzt `LIB`). Die Sniffnet-CI installiert Npcap per OEM-Installer über ein Secret, das wir nicht haben, und
  lässt Windows ohne das Secret bei Pull Requests aus. Bei uns ist also zuerst `fmt`, `check` und `clippy` realistisch. Ob
  `cargo test` in der CI ohne Npcap läuft, muss sich zeigen.

## 8. Reihenfolge

1. Einrichten (Abschnitt 1 bis 3), `cargo check --workspace` und die echte Fehlerliste mit Abschnitt 4 abgleichen. **Erledigt** (2026-11-02).
2. Programm bauen und starten, ein Mitschnitt mit Npcap. **Teilweise:** Debug- und Release-Fassung bauen, das Fenster startet ohne
   Konsole und mit Icon, der Helfer schneidet im Test mit; Mitschnitt im Fenster vom Nutzer getestet (2026-11-02).
3. `cargo test`, Pfade und Rechte. **Tests grün** (2026-11-02), Helfer erbt offene Dateien gelöst; Rechte von `mcp-access.json` geprüft (Abschnitt 5 Punkt 9). Offen: MCP-Integrationstests
   nicht von den echten Einstellungen getrennt (Abschnitt 4).
4. Windows-Eigenheiten aus Abschnitt 5. **Teilweise:** Adapternamen, Start ohne Npcap, C-Laufzeit, Npcap-Timeout erledigt.
5. CI, Lizenzliste, `deny.toml`. **Lizenzliste und `deny.toml` erledigt**, CI-Job für Windows offen.
6. Installer (unsigniert), Test auf sauberem System, README; dann **Weitergabe an die Tester** als Datei (Abschnitt 6). **Installer
   und Tester-Anleitung erledigt**, erste Tester-Fassung 0.3.11 gebaut; offen: Test auf sauberem System, README, MCP-Einrichtung
   (`claude mcp add …`) in `docs/windows-tester.md`. README hat seit 2026-11-03 einen Abschnitt Windows. **Signierter Installer
   0.4.0 im Release `v0.4.0`** (2026-11-03).
7. Signatur beantragen (Abschnitt 6.1), danach signierte Installer. **Erledigt** (2026-11-03): Certum Open Source, Cloud; mit Smart
   App Control getestet. `dev/release.sh` nimmt den Installer seit 2026-11-03 mit.

**Beginn (Nutzer, 2026-11-02):** Windows wird **vor** dem ersten Release gemacht, weil andere Tester eine Windows-Fassung
brauchen; MCP ist fertig. Der Haltepunkt aus `PLAN.md` 4.10 ist seit 2026-11-02 aufgehoben.

**Noch offen (Stand 2026-12-15):** 0.5.2 am TAP prüfen, sobald einer verfügbar ist (oben unter „0.5.1 und 0.5.2“), Test von 0.5.0 unter Windows zu Ende führen (oben unter „v0.5.0“, Schritt 2; das Update von 0.4.0
mit dem Installer lief beim Nutzer reibungslos), CI-Job für Windows (Abschnitt 7), Test auf einem sauberen System (Deinstallation, Update über eine
ältere Version, Start ohne Npcap), MCP-Einrichtung in `docs/windows-tester.md`, MCP-Integrationstests von den echten Einstellungen trennen.
