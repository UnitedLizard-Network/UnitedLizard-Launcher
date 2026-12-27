set -eu
python3 audit.py --release
tar -cf - Launcher.jar flat.jar gson.jar logo.png unitedlizard apache.txt lucide.txt GPL.txt LGPL.txt MIT.txt HINWEISE.txt credits.txt Spielhilfe.txt -C lin runtime horizon versions | gzip -1 > payload
out=../UnitedLizard-Horizon-1.1-RC5-Linux-x64.run
sed "s/SHA_TO_REPLACE/$(sha256sum payload|cut -d' ' -f1)/" header > "$out"
cat payload >> "$out"
chmod +x "$out"
