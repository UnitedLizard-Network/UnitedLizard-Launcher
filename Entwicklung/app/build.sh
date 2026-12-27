set -eu
cd "$(dirname "$0")"
python3 audit.py "$@"
bash test6.sh
mkdir -p classes
find classes -maxdepth 1 -type f -name '*.class' -delete
java -m jdk.compiler/com.sun.tools.javac.Main -encoding UTF-8 -cp flat.jar:gson.jar -d classes Engine.java Service.java Launcher.java
python3 - <<'PY'
import zipfile,pathlib,hashlib
with zipfile.ZipFile("Launcher.jar","w",8) as z:
 def hash_client(folder):
  p=next(pathlib.Path(folder,"versions").glob("*/horizon-client"+(".exe" if folder=="win" else "")))
  with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
 z.writestr("hashes.properties","linux="+hash_client("lin")+"\nwindows="+hash_client("win")+"\n"+"".join(f.stem+"="+hashlib.sha256(f.read_bytes()).hexdigest()+"\n" for f in sorted(pathlib.Path("builtin").glob("*.hmod"))))
 z.write("feed.properties")
 z.write("credits.txt")
 z.write("MF","META-INF/MANIFEST.MF")
 for d in ['classes','icons','builtin','packs','legal']:
  for f in pathlib.Path(d).glob('*'):
   if f.is_file() and (d!='classes' or f.suffix=='.class'): z.write(f,f.name if d=='classes' else str(f))
 for f in ['hero.png','logo.png','mods.json','Neu.txt']:z.write(f)
PY
