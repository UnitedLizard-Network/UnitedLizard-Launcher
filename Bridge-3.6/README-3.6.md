# UnitedLizardBridge 3.6.0 für Paper 26.4

Für den Test den Server stoppen, das bisherige Plugin samt Daten sichern und die alte JAR aus plugins entfernen. Nur die neue JAR in plugins ablegen. Das Datenverzeichnis behalten. Nach dem Neustart auf Fehler im Log achten. Bei Problemen zurück auf 3.5 und die Sicherung wechseln.

Beide Spieler benötigen UnitedLizard Night 1.1 RC3 und die Berechtigung `unitedlizard.use`. Bei einem Proxy muss der Kanal `unitedlizard:bridge_v1` samt Registrierung zum jeweiligen Paper-Server gelangen. Die Bridge läuft auf jedem beteiligten Paper-Server. Für die bestehenden Proxy-Funktionen gilt weiterhin README-3.5.md.

Der Client meldet den Kanal an. Nach ready36 übermittelt er mit wear36 nur das aktive Outfit als Ganzzahl. Die Bridge validiert alle Felder und ergänzt UUID und Entity-ID aus der Verbindung. Sichtbare Spieler derselben Welt im Trackingbereich bekommen look36. hide36 löscht die Anzeige. Nach 10 Sekunden wird der Zustand erneut übertragen. Maximal 256 fremde Outfits pro Betrachter. Die Bridge hält diese Daten nur im Arbeitsspeicher. Skins, Slotinhalte und Entwürfe werden nicht versendet.

## Test mit zwei Konten

1. A legt Flügel an und klickt auf Übernehmen. B tritt später bei. B muss die Flügel sehen.
2. A ändert nur die Vorschau. B muss weiterhin die alten Flügel sehen. Erst nach Übernehmen muss der Wechsel sichtbar sein.
3. Unsichtbarkeit, Weltwechsel, Ausloggen und erneutes Betreten prüfen. Beim Abmelden darf kein Effekt zurückbleiben.
4. Ohne Bridge bleibt die eigene Garderobe verfügbar.

Die Test-JAR ist mit Java 21 gegen die Paper-API 1.21.4 und Adventure 4.20 gebaut. Das Plugin deklariert wie bisher Paper 26.4. Vor dem Produktiveinsatz auf dem Zielserver prüfen. Kein Live-Server-Test erfolgt.
