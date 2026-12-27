import java.nio.file.*;
import java.util.*;
import javax.swing.*;
import java.io.*;
import static java.nio.file.Files.*;

class ComplianceTest {
 static void check(boolean ok){if(!ok)throw new AssertionError();}
 static void reject(Engine.Visual v,String s)throws Exception{
  try{Engine.verifyMetadata(v,s);throw new AssertionError("Ungültige Metadaten akzeptiert");}
  catch(IOException expected){}
 }
 public static void main(String[] args)throws Exception{
  if(System.getProperty("ul.home")==null)throw new IllegalArgumentException();
  Engine e=new Engine();
  createDirectories(e.game());
  check(!e.allowed("skin")&&!e.allowed("updates"));
  writeString(e.game().resolve("options.txt"),"resourcePacks:[\"vanilla\"]\n");
  for(var v:Engine.visuals){
   String meta=readString(Path.of("tests",v.version()+".json"));
   Engine.verifyMetadata(v,meta);
   for(String part:List.of(v.sha512(),v.version(),v.project(),v.url()))reject(v,meta.replace(part,"wrong"));
   String setting=v.folder().equals("shaderpacks")?"shader":"fresh";
   e.options.setProperty(setting,"false");e.provide(v);
   check(!exists(e.game().resolve(v.folder())));
   if(args.length>0){
    Path original=Path.of(args[0],v.version()+".zip");
    check(Engine.sha(original).equals(v.hash())&&size(original)==v.bytes());
    copy(original,createDirectories(Engine.root.resolve("visual-cache")).resolve(v.hash()+".zip"));
    e.options.setProperty(setting,"true");
    for(String name:Engine.profiles){
     e.profile=name;createDirectories(e.game());
     Path opts=e.game().resolve("options.txt");
     if(!exists(opts))writeString(opts,"resourcePacks:[\"vanilla\"]\n");
     Path folder=createDirectories(e.game().resolve(v.folder()));
     Path side=folder.resolve(v.name()+".txt");
     if(setting.equals("shader"))writeString(side,"WATER_REFLECT_QUALITY=2\nIMAGE_SHARPENING=1\nBLOCK_REFLECT_QUALITY=3\n");
     e.provide(v);
     check(mismatch(original,folder.resolve(v.name()))==-1);
     if(setting.equals("shader")){
      String s=readString(side);
      check(s.contains("BLOCK_REFLECT_QUALITY=0")&&s.contains("WATER_REFLECT_QUALITY=2")&&s.contains("IMAGE_SHARPENING=1"));
      writeString(side,"USER=1");e.provide(v);check(readString(side).equals("USER=1"));
     }else check(readString(opts).contains(v.name()));
    }
    e.profile="Balanced";
   }
  }
  var preview=createDirectories(e.game().resolve("horizon-mod-data/unitedlizard")).resolve("profile36.bin");
  writeString(preview,"private");
  Service.backup(e);
  try(var files=list(Service.backups.resolve(e.id()))){
   try(var archive=new java.util.zip.ZipFile(files.findFirst().orElseThrow().toFile())){
    check(archive.stream().noneMatch(n->n.getName().endsWith("profile36.bin")));
   }
  }
  e.previewSkin();check(!exists(preview));
  SwingUtilities.invokeAndWait(()->{
   var l=new Launcher();l.e=e;
   var panel=l.legalPanel();
   panel.setSize(818,520);Launcher.layout(panel);
   var tabs=(JTabbedPane)panel.getComponent(0);
   check(tabs.getTabCount()==6);
   for(String id:Engine.read("legal/index.txt").strip().split("\\R"))check(!Engine.read("legal/"+id+".txt").isBlank());
   JPanel flags=(JPanel)((JPanel)panel.getComponent(1)).getComponent(1);
   ((JCheckBox)flags.getComponent(0)).doClick();check(e.allowed("skin"));
   var props=new Properties();
   try(var in=newInputStream(Launcher.prefs)){props.load(in);}catch(IOException exc){throw new AssertionError(exc);}
   check(props.getProperty("skin").equals("true"));
  });
  System.out.println("OK Menü, Datenschutz, Modrinth und "+(args.length>0?"beide Originalpakete / fünf Profile":"Offline-Prüfung"));
 }
}
