"""Reconstruct source trees or compile RC5 launcher classes. No installation."""
import hashlib, json, os, shutil, subprocess, sys, zipfile
from pathlib import Path
os.chdir(Path(__file__).resolve().parent)
rc = Path('RC5')
out = Path('out')
def digest(p):
    with p.open('rb') as f:
        return hashlib.file_digest(f,'sha256').hexdigest()
def require(value, message):
    if not value:
        raise SystemExit(message)
def read(name):
    return json.loads(Path('Referenz',name+'.json').read_text(encoding='utf8'))
def unpack(kind):
    archive = {'desktop':'Horizon-0342a42','mac':'Horizon-0342a42',
               'sdk':'Mod-SDK-c666da0','launcher':'Horizon-Launcher-5600ce2'}[kind]
    dest = out/kind
    dest.mkdir(parents=True,exist_ok=False)
    subprocess.run(['tar','-xzf','Quellen/'+archive+'.tar.gz','-C',dest,'--strip-components=1'],check=True)
    if kind=='desktop':
        for name, info in read('Horizon-Aenderungen').items():
            f=dest/name
            require((digest(f) if f.exists() else None)==info['vorher'],name)
            f.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(rc/'Horizon-Aenderungen'/name,f)
            require(digest(f)==info['nachher'],name)
    if kind in ('desktop','mac'):
        shutil.copytree(rc/'Mods'/('united-'+kind),dest/'united')
    print(dest)
def compile_java(platform,strict=True):
    target=out/('classes-'+platform)
    target.mkdir(parents=True,exist_ok=False)
    cp=os.pathsep.join(str(rc/'Java-Libs'/j) for j in ('flat.jar','gson.jar'))
    sources=[rc/'java'/platform/(n+'.java') for n in ('Engine','Service','Launcher')]
    subprocess.run(['java','-m','jdk.compiler/com.sun.tools.javac.Main','-encoding','UTF-8','-cp',cp,'-d',target,*sources],check=True)
    if strict:
        expected={k:v for k,v in read('JAR-Inhalte')[platform].items() if k.endswith('.class')}
        actual={p.name:digest(p) for p in target.glob('*.class')}
        require(actual==expected,'Klassen unterscheiden sich von RC5. JDK und Quellen prüfen.')
        print(platform,len(actual),'Klassen identisch')
    return target
def jar(platform,inputs):
    # Private local rebuild. Existing profiles are supplied separately.
    entries=read('JAR-Inhalte')[platform]
    require(platform in ('desktop','mac'),'Plattform prüfen')
    classes=compile_java(platform,False)
    folder=out/('java-'+platform)
    folder.mkdir(exist_ok=False)
    shutil.copytree(rc/'Java-Libs',folder,dirs_exist_ok=True)
    hashes=dict(line.split('=',1) for line in (rc/'Ressourcen'/platform/'hashes.properties').read_text().splitlines() if '=' in line)
    for system,filename in [('linux','horizon-client'),('windows','horizon-client.exe')]:
        if (inputs/filename).is_file():
            hashes[system]=digest(inputs/filename)
    resources={}
    for name in entries:
        if name.endswith('.class') or name=='hashes.properties':
            continue
        if name.startswith(('builtin/','packs/')):
            f=inputs/name
            if name.endswith('.hmod'):
                hashes[f.stem]=digest(f)
        else:
            f=rc/'Ressourcen/gemeinsam'/name
        resources[name]=f.read_bytes()
    resources['hashes.properties']=''.join(f'{k}={v}\n' for k,v in hashes.items()).encode('ascii')
    with zipfile.ZipFile(folder/'Launcher.jar','x',zipfile.ZIP_DEFLATED) as z:
        for name,data in resources.items():
            z.writestr(name,data)
        for f in classes.glob('*.class'):
            z.write(f,f.name)
    print(folder)
if __name__=='__main__':
    match sys.argv[1:]:
        case ['verify']:
            lines=Path('SHA256SUMS').read_text(encoding='utf8').splitlines()
            for line in lines:
                value,name=line.split('  ',1)
                require(digest(Path(name))==value,name)
            print(len(lines),'Dateien geprüft')
        case ['unpack',kind]: unpack(kind)
        case ['java']:
            for p in ['desktop','mac']: compile_java(p)
        case ['jar',platform,folder]: jar(platform,Path(folder))
        case _: sys.exit('build.py verify | unpack desktop|mac|launcher|sdk | java | jar desktop|mac INPUT')
