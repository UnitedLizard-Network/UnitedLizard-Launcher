"""Restore only the reviewed input files from the original RC5 launchers."""
from pathlib import Path
import sys,zipfile,json,hashlib
from tweaks import convert
root=Path(__file__).resolve().parent
locked=json.loads((root/'review-lock.json').read_text())
def take(name,data):
 if hashlib.sha256(data).hexdigest()!=locked[name]:raise ValueError(name)
 p=root/name
 if p.exists():
  if p.read_bytes()!=data:raise ValueError('Bestehende Datei weicht ab: '+name)
  return
 p.parent.mkdir(parents=True,exist_ok=True)
 with p.open('xb') as f:f.write(data)
def restore(jar,mac):
 with zipfile.ZipFile(jar) as z:
  for name in locked:
   if mac and name=='mac/unitedlizard.hmod':take(name,z.read('builtin/unitedlizard.hmod'))
   if not mac:
    if name.startswith('packs/'):take(name,convert(name,z.read(name)))
    if name.startswith(('builtin/','icons/')) or name in ('logo.png','hero.png'):take(name,z.read(name))
    if name in ('flat.jar','gson.jar'):take(name,(jar.parent/name).read_bytes())
if __name__=='__main__':
 if len(sys.argv)!=3:raise SystemExit('restore.py <Linux-Launcher.jar> <Mac-Launcher.jar>')
 restore(Path(sys.argv[1]),False)
 restore(Path(sys.argv[2]),True)
 print('RC5-Eingaben geprüft und wiederhergestellt')
