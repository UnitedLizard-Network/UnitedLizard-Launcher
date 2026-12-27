"""Private source review and fail-closed checks for packaging. No network."""
import tweaks
import hashlib,io,json,sys,zipfile
from pathlib import Path, PurePosixPath
ROOT=Path(__file__).resolve().parent
def digest(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def audit(root, public=False):
 errors=[]
 def require(ok,message):
  if not ok: errors.append(message)
 locked=json.loads((root/'review-lock.json').read_text())
 for name,expected in locked.items():
  p=root/name
  require(p.is_file() and not p.is_symlink() and digest(p)==expected,'Geändert oder fehlt: '+name)
 for group in ('builtin','icons','packs','legal','mac'):
  for p in (root/group).rglob('*'):
   require(not p.is_symlink() and (p.is_dir() or p.relative_to(root).as_posix() in locked),'Ungeprüfter Inhalt: '+p.name)
 def inspect(data,level=0):
  if level>3:raise ValueError('Zu tief verschachtelt')
  with zipfile.ZipFile(io.BytesIO(data)) as z:
   names=set()
   for f in z.infolist():
    n=f.filename
    if n in names or n.startswith('/') or '..' in PurePosixPath(n).parts or '\\' in n or ':' in n:raise ValueError('Ungültiger Archivpfad '+n)
    names.add(n)
    if n.lower().endswith(('.jar','.exe','.dll','.class','.key','.pem','.so','.dylib')) or PurePosixPath(n).name.lower() in ('accounts.json','servers.dat','launcher_accounts.json','profile36.bin','.env'):raise ValueError('Unerwartete Datei '+n)
    if n.lower().endswith(('.zip','.mrpack','.hmod')):inspect(z.read(f),level+1)
    if 'vanillatweaks' in n.lower() and n.lower().endswith('.zip'):errors.append('Separates Vanilla-Tweaks-Archiv: '+n)
   if 'modrinth.index.json' in names:require(not json.loads(z.read('modrinth.index.json'))['files'],'Zusätzliche Paketquellen prüfen')
   if 'mod.wasm' in names:
    import tomllib
    d=tomllib.loads(z.read('horizon-mod.toml').decode())
    require(hashlib.sha512(z.read('mod.wasm')).hexdigest()==d['wasm']['sha512'],'Modul stimmt nicht mit Manifest überein')
 for name,h in locked.items():
  p=root/name
  if name.endswith(('.mrpack','.hmod')) and p.is_file() and digest(p)==h:inspect(p.read_bytes())
 require((root/'credits.txt').read_bytes()==tweaks.CREDITS,'credits.txt prüfen')
 for name in ['legal/Credits.txt','Veroeffentlichung.md','HINWEISE.txt']:
  require(tweaks.CREDITS in (root/name).read_bytes(),'Vanilla-Tweaks-Nennung fehlt in '+name)
 require(set(tweaks.SOURCES)=={k for k in locked if k.endswith('.mrpack')} and len(tweaks.SOURCES)==5,'Fünf Profile erforderlich')
 for name in tweaks.SOURCES:
  p=root/name
  if p.is_file() and digest(p)==locked.get(name):
   try:require(tweaks.validate(p) in (root/'Service.java').read_text(),'Migration und Paket weichen ab')
   except (ValueError,KeyError,zipfile.BadZipFile) as ex:errors.append(str(ex))
 for f in ['Launcher.java' ,'setup.nsi','HINWEISE.txt','legal/Anbieter.txt']:
  s=(root/f).read_text()
  require('Kein offizielles Minecraft-Produkt' in s and 'Rust Edition' not in s,'Kennzeichnung fehlt in '+f)
 index=set((root/'legal/index.txt').read_text().splitlines())
 require(index=={p.stem for p in (root/'legal').glob('*.txt')}-{'Anbieter','Datenschutz','Quellen','Credits','Nutzung','index'},'Lizenzverzeichnis unvollständig')
 for mod in ['zoom','coords_hud','fps_overlay','keystrokes']:
  with zipfile.ZipFile(root/'builtin'/(mod+'.hmod')) as z:
   require(z.read('LICENSE')==(root/'legal'/(mod+'.txt')).read_bytes(),'Lizenz fehlt für '+mod)
 for jar in ['gson.jar','flat.jar']:
  with zipfile.ZipFile(root/jar) as z:require(z.testzip() is None,'Defekt: '+jar)
 if public:
  for platform in ['lin','win']:
   base=root/platform/'runtime'
   require((base/'release').is_file() and 'Temurin-25.0.5.1+2' in (base/'release').read_text(),'Java-Version prüfen: '+platform)
   for n in ('LICENSE','ASSEMBLY_EXCEPTION','ADDITIONAL_LICENSE_INFO'):
    f=base/'legal/java.base'/n
    require(f.is_file() and f.read_text()==(root/'legal'/('Java-'+n+'.txt')).read_text(),'Java-Lizenz prüfen: '+str(f))
   for folder in (root/platform/'versions').glob('*'):
    require((folder/'LICENSE').is_file() and (folder/'LICENSES/GPL-3.0.txt').is_file(),'Horizon-Lizenzen fehlen: '+str(folder))
   require(any((root/platform/'versions').glob('*/horizon-client*')),'Client fehlt: '+platform)
  for f in ['Anbieter','Datenschutz','Quellen']:
   require('OFFEN' not in (root/'legal'/(f+'.txt')).read_text(),f+' unvollständig')
  sites=root/'nachweise/Publikationsseiten.md'
  if sites.is_file() and not sites.is_symlink():
   content=sites.read_text()
   require(tweaks.CREDITS.decode().strip() in content and 'kostenlos' in content.lower() and any(url.startswith('https://') and 'vanillatweaks.net' not in url for url in content.split()),'Veröffentlichungsnachweis prüfen')
  for topic in ['Anmeldefreigabe' ,'Publikationsseiten','HorizonQuellen','JavaQuellen','CosmeticRechte','Datenschutz','Paketfreigabe']:
   p=root/'nachweise'/(topic+'.md')
   require(p.is_file() and not p.is_symlink() and bool(p.read_text().strip()) and 'OFFEN' not in p.read_text(),'Manueller Nachweis fehlt: '+topic)
 return sorted(set(errors))
if __name__=='__main__':
 import argparse
 p=argparse.ArgumentParser()
 p.add_argument('--release',action='store_true')
 a=p.parse_args()
 errors=audit(ROOT,a.release)
 for x in errors:print('STOPP',x)
 if errors:sys.exit(1)
 print('Technische Kontrolle bestanden. Keine rechtliche Freigabe.')
