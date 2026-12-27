# UnitedLizardBridge 3.5.0 für Paper 26.4

Nur für Serverbetreiber. In einer Testumgebung den Server stoppen, das bisherige Plugin und dessen Daten sichern, die alte JAR aus plugins herausnehmen und ausschließlich die 3.5.0-JAR ablegen. Nach dem Start die Konsole auf Fehler prüfen.

Im Datenverzeichnis des Plugins wird servers.txt angelegt. Standardmäßig gibt es keine Wechselziele. Für den Wechsel über einen kompatiblen Proxy dessen interne Servernamen einzeln eintragen und neu starten. Zulässig sind bis zu acht verschiedene Namen aus 1 bis 32 ASCII-Buchstaben, Ziffern, Bindestrichen oder Unterstrichen. Der Proxy muss BungeeCord-Plugin-Nachrichten unterstützen. Die Berechtigung unitedlizard.switch ist standardmäßig aktiv. Der Proxy muss eigene Zugangsbeschränkungen selbst durchsetzen.

Im Spiel unter Freunde die Liste aktualisieren. Die Proxy-Ziele gelten nur für das Netzwerkmenü im laufenden Spiel. Die Startseite zeigt unabhängig davon nur UnitedLizard.

Der Testbuild enthält unveränderte Klassen aus 3.4 und zwei mit Java 21 gegen lokale API-Signaturen gebaute Klassen. Ein vollständiger Neubau mit der echten Paper-API und Live-Tests stehen aus. Zum Neubau im Quellordner die passende API und Abhängigkeiten über PAPER_CP bereitstellen und mit einem passenden JDK ausführen.

```bash
mkdir -p out
javac -proc:none -encoding UTF-8 -cp "$PAPER_CP" -d out *.java
jar --create --file UnitedLizardBridge-local.jar plugin.yml -C out de
```
