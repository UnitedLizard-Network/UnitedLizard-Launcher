"""Combine the reviewed RC5 inputs in memory. Never emit a standalone VT archive."""
import io,hashlib,zipfile,json
from pathlib import Path
from functools import lru_cache

ROOT=Path(__file__).resolve().parent
SOURCES=json.loads((ROOT/'tests/rc5-profiles.json').read_text())
CREDITS=b'Credits:\nVanilla Tweaks: https://vanillatweaks.net/\n'
UI='UnitedLizard-UI.zip'
VT='VanillaTweaks_r662187_MC26.4.x.zip'
NIGHT='UnitedLizard-Night.zip'
PREFIX='overrides/resourcepacks/'
def sha(b):return hashlib.sha256(b).hexdigest()
def require(value,why):
 if not value: raise ValueError(why)
def unpack(blob):
 with zipfile.ZipFile(io.BytesIO(blob)) as archive:
  require(len(set(archive.namelist()))==len(archive.namelist()),'Doppelter Pfad')
  return {n:archive.read(n) for n in archive.namelist()}
def encode(obj):
 return (json.dumps(obj,ensure_ascii=False,indent=2)+'\n').encode()
def package(files):
 buf=io.BytesIO()
 with zipfile.ZipFile(buf,'w',zipfile.ZIP_STORED) as z:
  for name in sorted(files):
   item=zipfile.ZipInfo(name,(1980,1,1,0,0,0));item.create_system=3;item.external_attr=0o100644<<16
   z.writestr(item,files[name])
 return buf.getvalue()

@lru_cache(maxsize=1)
def combine(vt,ui):
 origin=unpack(vt); extra=unpack(ui)
 require(set(origin)&set(extra)=={'pack.png','pack.mcmeta'},'Neue Überschneidungen prüfen')
 meta=json.loads(origin['pack.mcmeta'])
 meta['pack']=json.loads(extra['pack.mcmeta'])['pack']
 meta['pack']['description']='UnitedLizard Night · Menüs & Bedienelemente\nMit Vanilla Tweaks · vanillatweaks.net'
 files={**origin,**extra,'pack.mcmeta':encode(meta),'credits.txt':CREDITS}
 return package(files)
def convert(name,blob):
 require(sha(blob)==SOURCES[name],'Unerwartetes RC5-Profil '+name)
 f=unpack(blob)
 f[PREFIX+NIGHT]=combine(f.pop(PREFIX+VT),f.pop(PREFIX+UI))
 f['overrides/credits.txt']=f['credits.txt']=CREDITS
 opts=f['overrides/options.txt'].decode()
 before=f'"file/{VT}","file/{UI}"'
 require(opts.count(before)==1,'Ausgangsreihenfolge fehlt')
 f['overrides/options.txt']=opts.replace(before,f'"file/{NIGHT}"').encode()
 return package(f)
def validate(path):
 files=unpack(path.read_bytes())
 require(set(files)=={'modrinth.index.json','credits.txt','overrides/options.txt','overrides/credits.txt',PREFIX+NIGHT},'Ungeprüfte Profilstruktur')
 require(files['credits.txt']==files['overrides/credits.txt']==CREDITS,'Credits im Profil fehlen')
 opts=files['overrides/options.txt'].decode().splitlines()
 require([json.loads(l.split(':',1)[1]) for l in opts if l.startswith('resourcePacks:')]==[['vanilla','file/'+NIGHT]],'Falsche Packauswahl')
 content=unpack(files[PREFIX+NIGHT])
 require(content['credits.txt']==CREDITS,'Credits fehlen im Ressourcenpaket')
 require('overlays' in json.loads(content['pack.mcmeta']),'Overlays fehlen')
 require({'Selected Packs.txt','pumpkin_credits.txt'}<=content.keys(),'Quellenhinweise fehlen')
 require(not any(k.lower().endswith('.zip') for k in content),'Separates Archiv enthalten')
 proof=json.loads((ROOT/'tests/interface.json').read_text())
 require(len(proof)==35 and all(sha(content[k])==v for k,v in proof.items()),'UnitedLizard-Oberfläche unvollständig')
 return sha(files[PREFIX+NIGHT])
