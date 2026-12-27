import java.nio.file.*;
import static java.nio.file.Files.*;
import java.util.zip.*;
class TweaksTest {
 static void check(boolean ok){if(!ok)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
  if(System.getProperty("ul.home")==null)throw new IllegalArgumentException();
  Engine e=new Engine();
  for(String name:Engine.profiles){
   e.profile=name;
   Path game=e.game(),opts=game.resolve("options.txt"),dir=game.resolve("resourcepacks");
   Service.restorePack(e);
   check(Service.matchesFile(dir.resolve(Service.night),Service.nightSha));
   check(readString(game.resolve("credits.txt")).equals(Engine.read("credits.txt")));
   check(readString(opts).contains("file/"+Service.night));
   if(args.length==0)continue;
   delete(dir.resolve(Service.night));
   try(var archive=new ZipFile(args[0])){
    try(var old=new ZipInputStream(archive.getInputStream(archive.getEntry("packs/"+e.name()+".mrpack")))){
     for(ZipEntry item;(item=old.getNextEntry())!=null;){
      for(String n:new String[]{Service.oldUI,Service.oldTweaks})if(item.getName().equals("overrides/resourcepacks/"+n))copy(old,dir.resolve(n));
     }
    }
   }
   String legacy="lang:de_de\nresourcePacks:[\"vanilla\",\"file/"+Service.oldTweaks+"\",\"file/"+Service.oldUI+"\",\"file/extra.zip\"]\n";
   String disabled=legacy.replace("\"file/"+Service.oldTweaks+"\",","");
   writeString(opts,disabled);
   Service.migrateNight(e);check(readString(opts).equals(disabled));
   writeString(opts,legacy);
   var original=readAllBytes(dir.resolve(Service.oldUI));
   writeString(dir.resolve(Service.oldUI),"custom");
   Service.migrateNight(e);check(readString(opts).equals(legacy));
   write(dir.resolve(Service.oldUI),original);
   Service.migrateNight(e);Service.migrateNight(e);
   check(readString(opts).equals("lang:de_de\nresourcePacks:[\"vanilla\",\"file/"+Service.night+"\",\"file/extra.zip\"]\n"));
   check(Service.matchesFile(dir.resolve(Service.night),Service.nightSha));
   check(exists(dir.resolve(Service.oldTweaks))&&exists(dir.resolve(Service.oldUI)));
  }
  System.out.println("OK UnitedLizard Night · fünf Profile"+(args.length>0?" und RC5-Migration":""));
 }
}
