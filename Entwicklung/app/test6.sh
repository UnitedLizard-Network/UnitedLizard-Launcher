#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
python3 audit.py
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
java -m jdk.compiler/com.sun.tools.javac.Main -encoding UTF-8 -cp flat.jar:gson.jar -d "$tmp" Engine.java Service.java Launcher.java ComplianceTest.java TweaksTest.java Checks.java ReleaseTest.java Feed.java
cp tests/hashes.properties "$tmp/"
for name in Checks ReleaseTest ComplianceTest;do
 java -Djava.awt.headless=true "-Dul.home=$tmp/$name" -cp "$tmp:.:flat.jar:gson.jar" "$name" "$@"
done
java -Djava.awt.headless=true "-Dul.home=$tmp/TweaksTest" -cp "$tmp:.:flat.jar:gson.jar" TweaksTest ${UL_RC5_JAR:+"$UL_RC5_JAR"}
