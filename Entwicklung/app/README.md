# UnitedLizard Night · Interner Arbeitsstand zu RC5

Dieses Archiv enthält die Änderungen am Launcher und an den Prüfungen für Punkt 4 und die Punkte 6 bis 12. Es enthält keine Installer, Zugangsdaten, Minecraft-Dateien oder Grafikpakete. RC5 auf bereits installierten Rechnern bleibt unverändert. Kein offizielles Minecraft-Produkt. Weder von Mojang noch von Microsoft genehmigt oder mit ihnen verbunden.

## Herkunft

Die frühere Arbeitskopie wurde automatisch bereinigt. Grundlage sind die letzte gespeicherte Java-Quellfassung RC3, die RC5-Pakete und der aus den beiden RC5-Modulen ausgelesene Rust-Quellstand. Die RC5-Anpassung für die Shader-Optionen wurde rekonstruiert und anhand der ursprünglichen Archive getestet. Die originale Java-Quellfassung von RC5 stand nicht separat zur Verfügung. Die im RC5-AppImage und Windows-Setup enthaltenen Launcher.jar waren bytegleich. Die Mac-Ausgabe hat ein eigenes Modul und einen separaten Einstieg. Diese Arbeitskopie ersetzt weder den nativen Horizon-Baum noch das ausstehende Angebot des vollständigen zugehörigen Quellcodes.

## Testen

Voraussetzungen sind ein JDK ab 21, Bash und Python ab 3.11. Für den internen Test in app die originalen RC5-Ressourcen aus den bestehenden Paketen wiederherstellen. Der erste Pfad zeigt auf die extrahierte Launcher.jar aus Linux oder Windows, neben der flat.jar und gson.jar liegen. Der zweite verweist auf die Launcher.jar im Ordner Contents/Resources der Mac-App. restore.py arbeitet lokal, vergleicht jeden übernommenen Inhalt mit dem Prüfsummenverzeichnis und lehnt abweichende bestehende Dateien ab.

    cd app
    python3 restore.py /pfad/linux/Launcher.jar /pfad/mac/Launcher.jar
    bash test6.sh
    python3 audit.py --release

Für die erweiterten Tests optional den Ordner mit den ursprünglichen Modrinth-Archiven 2xpwnIdv.zip und fokAwHpM.zip an test6.sh übergeben. Weder die Anmeldung noch eine Minecraft-Installation werden benötigt. Die Modrinth-Antworten unter tests sind feste Testdaten. Die Offline-Prüfung lädt keine Dateien.

## Build und Freigabe

build.sh startet zuerst die technische Prüfung und die Tests. Die Skripte unter release14 werden aus dem Verzeichnis über app aufgerufen. Sie sowie setup.nsi und package.sh prüfen zusätzlich die Freigabe. Die Installerskripte setzen die vorbereitete interne Build-Umgebung mit Plattformdateien, NSIS, AppImage-Werkzeugen und Mac-Staging voraus. Für diese Arbeit wurde kein Installer erzeugt. Die älteren RC5-Skripte außerhalb dieser Arbeitskopie sind nicht erfasst.

Eine öffentliche Paketierung wird derzeit absichtlich gestoppt. Interne Entwicklungsprüfungen benötigen keine Nachweise. Für eine spätere Freigabe müssen die offenen Texte ersetzt, die Pakete überprüft und die Entscheidungen unter nachweise dokumentiert werden. Für jeden vom Prüfer benannten Vorgang eine gleichnamige Markdown-Datei mit Referenz, Umfang, Datum und verantwortlicher Prüfung ablegen. Keine Schlüssel oder personenbezogenen Verträge hinzufügen. Ein Dateiname beweist keine Berechtigung. Diese Sperren kontrollieren das Vorhandensein der Dokumentation und ersetzen keine fachliche Prüfung. Die Prüfung deckt die erfassten Eingaben ab. Sie kann weder fremde Pixel erkennen noch unbekannte Bibliotheken rechtlich einordnen.

review-lock.json hält SHA-256-Werte der geprüften Eingaben fest. Bei Änderungen gezielt die betroffenen Dateien und Differenzen prüfen und nur die zugehörigen Einträge aktualisieren. Neue Dateien unter legal auch in legal/index.txt aufnehmen. Die Prüfliste ist Teil des Quellstands und nicht digital signiert.

## Vanilla Tweaks · 27. Dezember 2026

Credits:
Vanilla Tweaks: https://vanillatweaks.net/

Die Integration in Punkt 4 verwendet die bereits vorhandenen Originaldateien aus RC5. Bei der Wiederherstellung erzeugt tweaks.py aus den geprüften Eingaben das gemeinsame Ressourcenpaket UnitedLizard-Night.zip. Alle Profile verwenden dasselbe Ergebnis. Die eigenständige Vanilla-Tweaks-ZIP wird nicht in die neuen Profile übernommen. Die Oberfläche ergänzt 35 Dateien für Menüs und Bedienelemente. Die Kompatibilitätseinträge, die ursprüngliche Auswahlliste und die weiteren Urheberhinweise bleiben erhalten. Das Format 104 entspricht der bisherigen UnitedLizard-Oberfläche.

Bei der ersten Einrichtung nach einem späteren Build wird die alte Kombination nur ersetzt, wenn beide Archive den erwarteten RC5-Prüfsummen entsprechen und direkt hintereinander in der ursprünglichen Reihenfolge aktiviert sind. Alte lokale Dateien bleiben erhalten. Bei geänderten Profilen kann über die Reparatur das neue Paket ergänzt und im Spiel manuell gewählt werden. Eigene Einstellungen werden nicht automatisch durch die neue Kombination ersetzt. Für die zusätzlichen Migrationstests kann UL_RC5_JAR auf den absoluten Pfad der originalen Launcher.jar für Linux oder Windows gesetzt werden.

Vor der öffentlichen Verteilung den Block aus credits.txt unverändert auf allen Hauptplattformen einfügen. Veroeffentlichung.md enthält eine Textvorlage. Zugang und Nutzung des Packs müssen für die Community kostenlos bleiben. Keine Spende, Mitgliedschaft oder Zahlung zur Freischaltung verlangen. Den Nachweis in nachweise/Publikationsseiten.md mit den konkreten Seiten, Datum und Prüfung der freien Zugänglichkeit dokumentieren. Eine solche Veröffentlichung wurde nicht durchgeführt. Bedingungen unter https://vanillatweaks.net/terms/
