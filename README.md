# UnitedLizard Variante B · Quellpaket für 1.1 RC5

Stand 27.12.2026. Private Arbeitskopie für die Zuordnung zu den drei vorhandenen RC5-Downloads. Keine Veröffentlichung oder Freigabe. Die Dateinamen und SHA-256-Werte der Downloads stehen in Referenz/RC5-SHA256.json. Die dort aufgeführten Verzeichnisnamen sind Prüfpfade der extrahierten Originale.

## Zuordnung

- RC5/java/desktop enthält den Java-Launcher für AppImage und Windows. RC5/java/mac enthält die macOS-Variante. Die Quellen wurden aus dem vorherigen Stand und den Änderungen zu RC5 rekonstruiert. Referenz/JAR-Inhalte.json enthält die Prüfsummen der einzelnen JAR-Einträge.
- Quellen/Horizon-0342a42.tar.gz enthält das vollständige Ausgangsprojekt 0342a42bd8279d6d5ba4b06ef6f3271b797f5667. UnitedLizard änderte am 26.12.2026 für Linux und Windows unter anderem Fenster, Startgrafik, Menüs, Beitritt, Eingabe, Wind und Rendering. RC5/Horizon-Aenderungen enthält alle 22 ermittelten geänderten oder neuen Dateien mit ihren Originalpfaden. Das Skript kontrolliert die Hashes vor und nach dem Kopieren. macOS verwendet den ursprünglichen Client.
- Quellen/Horizon-Launcher-5600ce2.tar.gz enthält den nativen Horizon-Launcher 0.2.131, Commit 5600ce26c2532f6b951c4f0df0ccb0c8b16c164f. Der zusätzliche UnitedLizard-Launcher steht separat unter RC5/java.
- RC5/Mods enthält die Quellen aus den HMODs einschließlich der zum Kompilieren benötigten Grafik src/window.png aus dem Projektbestand. Diese Grafik wurde in beiden WASM-Modulen bytegenau gefunden. Die vier Zusatzmods nutzen das SDK c666da0ce8ba97d5542e9d321d40f9df10455e29 in Quellen/Mod-SDK-c666da0.tar.gz. Das Serverplugin steht unter Bridge-3.6. Für dessen Build benötigt bash build die Variable PAPER_CP mit Paper und Adventure.
- Quellen enthält auch FlatLaf 3.6.1, Gson 2.15.0, AppImage Type 2 fedfad5, NSIS 3.11 sowie die offiziellen Temurin-Quellen 25.0.5.1+2 und temurin-build. Die vier JRE-Metadaten unter Referenz weisen auf 1513e3f76ff3526c24d7d8610b38872fd653ab1f und Build-Stand 8d9fd6fa96e5066571a13823b07c2934e5958d8b. Für eigene Laufzeiten beide Archive separat entpacken und die Build-Anleitung im temurin-build-Projekt für die jeweilige Plattform befolgen.
- RC5/Bauvorlagen enthält Startskripte, Desktop-Eintrag, App-Metadaten und eine rekonstruierte NSIS-Vorlage. Referenz/Historisch dokumentiert frühere Zwischenstände mit anderen Pfaden. Deren Patch nicht erneut anwenden.
- Entwicklung/app enthält den späteren Arbeitsstand mit Compliance-Prüfungen, fünf kombinierten Ressourcenprofilen und Migration. Die geprüften Bibliotheken und HMODs liegen als Eingabedateien bei. Die zugehörigen Quellen stehen unter Quellen und RC5/Mods. Hinweise und Prüfliste wurden für dieses Archiv aktualisiert. Der Arbeitsstand hat keinen eigenen Installer.

## Quellen prüfen und bauen

Im entpackten Hauptordner mit Python ab 3.11, tar, JDK 21, Bash und patch arbeiten. Die Ausgabe erfolgt in out. Für jeden erneuten Build einen frischen Ausgabeordner verwenden. Die Prüfsummen vor eigenen Änderungen kontrollieren.

    python3 build.py verify
    python3 build.py java
    python3 build.py unpack desktop
    python3 build.py unpack mac
    python3 build.py unpack launcher
    python3 build.py unpack sdk
    bash Entwicklung/app/test6.sh

Für Rust werden die Build-Abhängigkeiten des jeweiligen Horizon-Projekts, rustup, Cargo, ein C/C++-Werkzeugsatz und Netzwerkzugriff für Paketquellen benötigt. Windows-Crossbuild mit MinGW-w64 und GNU-Ziel. Die folgenden Befehle bauen einzelne Komponenten. Die Prüfung der macOS-Mod verwendet einen separaten Patch vom 27.12.2026 ausschließlich für Testcode. Er berücksichtigt die lokale Zwischenablage dieser Variante. Die Originalquellen bleiben unter RC5 unverändert.

    rustup toolchain install 1.99.1 --profile minimal --component rust-src --target wasm32-unknown-unknown
    rustup target add x86_64-pc-windows-gnu
    patch -p1 -d out/mac/united < mac-tests.patch
    bash native.sh desktop-mod
    bash native.sh mac-mod
    bash native.sh linux
    bash native.sh windows
    bash native.sh launcher

Die Mod-Ausgabe liegt jeweils unter united/target/horizon-mod. Für die vier Zusatzmods den jeweiligen Ordner unter RC5/Mods kopieren und dort cargo horizon-mod build --wasm mit dem Werkzeug aus out/sdk ausführen. Die Manifeste pinnen die SDK-Version. Für den macOS-Client und die übrigen unveränderten Horizon-Programme gelten die Plattformschritte im entpackten Horizon-Projekt unter .github/workflows und tools/build-runtime.sh. Nur eigene freigegebene Anmeldedaten einsetzen. Compiler, System-SDKs, Cargo-Registry, Signaturschlüssel, Minecraft und externe Spiele-Downloads sind keine Bestandteile dieses Archivs.

## Eigene Änderungen lokal einsetzen

Zum Ersetzen der nativen Bibliotheks- und Clientteile die geänderten Quellen unter out bearbeiten und die betroffenen Komponenten neu bauen. Der Desktop-Client liegt unter target/fast bzw. target/x86_64-pc-windows-gnu/fast. Er gehört in der privaten Testkopie nach versions/nightly-2026-12-25-0342a42. Die Startskripte unter RC5/Bauvorlagen zeigen die jeweilige Ordnerstruktur und die Auswahl der macOS-Architektur. Die Prüfsummen im Java-Launcher müssen zu den eingesetzten Komponenten passen.

Für einen privaten Java-Neubau in einer frischen Arbeitskopie einen Ordner INPUT mit builtin/*.hmod und packs/*.mrpack gemäß Referenz/JAR-Inhalte.json bereitstellen. Für den historischen Ressourcenstand diese Verzeichnisse aus der eigenen Original-Launcher.jar entpacken. Unter macOS die Mac-Variante der Mod verwenden. Eigene HMODs vor dem Build einsetzen. Optional neue Desktop-Clients als INPUT/horizon-client und INPUT/horizon-client.exe ablegen. Das Skript berechnet die Prüfsummen für die eingesetzten Mods und Desktop-Clients neu. Auf dem Mac bei eigenen Client-Builds zusätzlich arm64 und x64 in RC5/Ressourcen/mac/hashes.properties anpassen.

    python3 build.py jar desktop INPUT
    python3 build.py jar mac INPUT

Die jeweilige Launcher.jar und beide Java-Bibliotheken stehen in out/java-desktop oder out/java-mac. Nur in einer isolierten Testkopie verwenden. RC5/Ressourcen enthält die UI-Quellen, Profilindizes, Optionen und die frühere Vanilla-Tweaks-Auswahl. Das historische eigenständige Vanilla-Tweaks-Archiv wird hier nicht weitergegeben. Für die Weiterentwicklung die kombinierten Profile und den zugehörigen neuen Launcher in Entwicklung verwenden. Die historische JAR ist allein aus diesem Archiv daher nicht bytegleich reproduzierbar.

## Prüfstand und Weitergabe

Mit OpenJDK 21.0.13.1 stimmten je 15 Launcher-Klassen bytegenau überein. Unter Linux mit Rust 1.99.1 bestanden je 75 Mod-Tests, für macOS mit dem genannten Testpatch. Die drei geänderten Shader und die Startgrafik wurden in beiden Desktop-Clients bytegenau gefunden. Keine vollständige binäre Reproduktion der nativen Programme, Laufzeiten oder Installer und keine Testausführung auf macOS oder Windows. SHA256SUMS prüft die Archivdateien, ersetzt aber keine digitale Signatur.

Die Lizenztexte und Autorenhinweise stehen unter Entwicklung/app/legal und in den jeweiligen Quellarchiven. Für Horizon gelten die mitgelieferten LGPL- und MIT-Hinweise. Die Bestandteile behalten ihre jeweiligen Lizenzen. Die öffentliche Downloadadresse ist offen. Vor Verteilung den geprüften Quellstand neben den zugehörigen Binärdownloads zugänglich machen und die Adresse in den Quellenhinweisen eintragen. Das Archiv ist keine öffentliche Downloadseite. Die übrigen Freigabeprüfungen in Entwicklung/app/audit.py bleiben aktiv. Veroeffentlichung.md behandelt die Ressourcenpakete.

Credits:
Vanilla Tweaks: https://vanillatweaks.net/
