from pathlib import Path
import plistlib,zipfile,shutil,hashlib,struct,subprocess
subprocess.run(['python3','app/audit.py','--release'],check=True)
d=Path('/tmp/ulmac')
import tarfile
for fn in ['aarch64.tgz','x64.tgz']:
 with tarfile.open(d/fn) as runtime:
  for item in ['LICENSE','ADDITIONAL_LICENSE_INFO','ASSEMBLY_EXCEPTION']:
   path=next(n for n in runtime.getnames() if n.endswith('/Contents/Home/legal/java.base/'+item))
   if runtime.extractfile(path).read()!=Path('app/legal/Java-'+item+'.txt').read_bytes():raise ValueError(fn+' '+item)
c=d/'volume/UnitedLizard Launcher.app/Contents'
r=c/'Resources';b=c/'MacOS'
for f in [r,b,d/'classes']:f.mkdir(parents=True,exist_ok=True)
shutil.copy('app/release14/UnitedLizard',b/'UnitedLizard')
(b/'UnitedLizard').chmod(0o755)
(c/'Info.plist').write_bytes(plistlib.dumps(dict(CFBundleName='UnitedLizard Launcher',CFBundleDisplayName='UnitedLizard Launcher',CFBundleIdentifier='net.unitedlizard.launcher',CFBundleExecutable='UnitedLizard',CFBundlePackageType='APPL',CFBundleIconFile='UnitedLizard.icns',CFBundleVersion='1.1.5',CFBundleShortVersionString='1.1.0',CFBundleInfoDictionaryVersion='6.0',NSHighResolutionCapable=True)))
(c/'PkgInfo').write_bytes(b'APPL????')
for name in 'flat.jar gson.jar logo.png Neu.txt credits.txt Spielhilfe.txt HINWEISE.txt GPL.txt LGPL.txt MIT.txt apache.txt lucide.txt'.split():shutil.copy(Path('app')/name,r/name)
png=(r/'logo.png').read_bytes()
(r/'UnitedLizard.icns').write_bytes(struct.pack('>4sI4sI',b'icns',len(png)+16,b'ic09',len(png)+8)+png)
(r/'HINWEISE.txt').write_text(Path('app/HINWEISE.txt').read_text().replace('angepassten Spielclient','originalen Spielclient').split('Der Spielclient basiert auf Horizon')[0]+'Unter macOS wird der originale Horizon-Client genutzt. Systemzwischenablage, native Bootanpassung und Pflanzenwind sind hier nicht integriert.\n')
hashes=''
for arch,j in [('arm64','aarch64'),('x64','x64')]:
 for fn in [f'horizon-macos-{arch}.zip',f'horizon-launcher-macos-{arch}.zip']:
  shutil.copy(d/fn,r/fn)
  with zipfile.ZipFile(r/fn) as z:
   assert not z.testzip()
   name='Horizon.app/Contents/MacOS/horizon-launcher' if 'launcher' in fn else f'horizon-macos-{arch}/horizon-client'
   with z.open(name) as f:
    magic=f.read(8);print(name,magic.hex(),oct(z.getinfo(name).external_attr>>16),flush=True)
   if 'launcher' not in fn:
    with z.open(name) as f:hashes+=arch+'='+hashlib.file_digest(f,'sha256').hexdigest()+'\n'
 shutil.copy(d/(j+'.tgz'),r/('java-'+arch+'.tgz'))
for stale in (d/'classes').glob('*.class'):stale.unlink()
for n in ('Launcher','Service','Engine'):
 s=Path('app/'+n+'.java').read_text().replace('new ProcessBuilder("xdg-open"','new ProcessBuilder("open"').replace('Engine.win?"windows":"linux"','System.getProperty("ul.macArch")').replace('app.resolve(win?"horizon/horizon-launcher.exe":"horizon/horizon-launcher")','Path.of(System.getProperty("ul.cli"))')
 (d/(n+'.java')).write_text(s)
subprocess.run(['java','-m','jdk.compiler/com.sun.tools.javac.Main','-encoding','UTF-8','-cp','app/flat.jar:app/gson.jar','-d',str(d/'classes')]+[str(d/(n+'.java')) for n in ('Engine','Service','Launcher')],check=True)
with zipfile.ZipFile('app/Launcher.jar') as old,zipfile.ZipFile(r/'Launcher.jar','w',8) as z:
 for name in old.namelist():
  if name.endswith('.class'):continue
  content=old.read(name)
  if name=='builtin/unitedlizard.hmod':content=Path('app/mac/unitedlizard.hmod').read_bytes()
  if name=='hashes.properties':
   mod=Path('app/mac/unitedlizard.hmod').read_bytes()
   content=(hashes+'unitedlizard='+hashlib.sha256(mod).hexdigest()+'\n'+''.join(a+'\n' for a in content.decode().splitlines() if not a.startswith(('linux=', 'windows=', 'unitedlizard=')))).encode()
  z.writestr(name,content)
 for f in (d/'classes').glob('*.class'):z.write(f,f.name)
(d/'volume/Lies mich.txt').write_text("""UnitedLizard Night 1.1 RC5 – macOS-Testversion
Kein offizielles Minecraft-Produkt. Weder von Mojang noch von Microsoft genehmigt oder mit ihnen verbunden.

Ziehe UnitedLizard Launcher.app in Programme und starte diese Kopie. Java und Horizon für Apple Silicon und Intel liegen bei. Die Ersteinrichtung benötigt Platz für das Entpacken, Internet und ein Microsoft-Konto mit Minecraft Java Edition.
Für den direkten Beitritt im Launcher „UnitedLizard.net“ wählen. Diese Ausgabe nutzt den originalen Horizon-Client mit dem UnitedLizard-Modul. Die native Bootanimation und der Direktbeitritt über „Jetzt Spielen“ im Spiel hängen von Client-Anpassungen ab, die für macOS fehlen.

Diese Testversion wurde unter Linux paketiert und ist weder mit einer Apple Developer ID signiert noch notarisiert. macOS kann die Ausführung verweigern. Der Start auf echter Mac-Hardware ist noch ungeprüft.

Daten und Protokoll liegen unter ~/Library/Application Support/UnitedLizard.
""")
