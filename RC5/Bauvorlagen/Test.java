import java.nio.file.*;
class Test{
 public static void main(String[] args)throws Exception{
  Engine e=new Engine();
  System.out.println(e.call("--version"));
  System.out.println(e.call("versions","--installed","--json"));
  for(String p:Engine.profiles){
   e.profile=p;e.ensure();e.ensure();
   var servers=e.game().resolve("servers.dat");
   try(var in=new java.io.DataInputStream(Files.newInputStream(servers))){
    in.readByte();in.readUTF();in.readByte();in.readUTF();in.readByte();
    if(in.readInt()!=1)throw new Error("Serverzahl");
    in.readByte();in.readUTF();in.readUTF();in.readByte();in.readUTF();
    if(!in.readUTF().equals("UnitedLizard.net"))throw new Error("Serverziel");
   }
   for(String k:Engine.overlays){
    if(e.enabled(k))throw new Error("HUD-Standard");
    e.builtins(k);e.ensure();if(!e.enabled(k))throw new Error("HUD-Wahl");e.builtins(k);
   }
   if(p.equals("Balanced")){
    for(String k:Engine.overlays)e.builtins(k);
    Files.delete(e.game().resolve(".ul-hud-11"));e.ensure();
    for(String k:Engine.overlays)if(e.enabled(k))throw new Error("Migration");
   }
   System.out.println("OK Server und HUD "+p);
   if(!e.account().isBlank())throw new Error();
   for(String k:Engine.mods.keySet())if(!Files.exists(e.game().resolve("horizon-mods/"+k+".hmod")))throw new Error();
   e.builtins("zoom");if(e.enabled("zoom"))throw new Error();
   e.builtins("zoom");if(!e.enabled("zoom"))throw new Error();
   e.builtins("unitedlizard");e.ensure();if(e.enabled("unitedlizard"))throw new Error();
   e.builtins("unitedlizard");e.ensure();if(!e.enabled("unitedlizard"))throw new Error();
   try(var r=Engine.resource("builtin/unitedlizard.hmod")){
    if(!java.util.Arrays.equals(r.readAllBytes(),Files.readAllBytes(e.game().resolve("horizon-mods/unitedlizard.hmod"))))throw new Error();
   }
   if(p.equals("Balanced")){var zoom=e.game().resolve("horizon-mods/zoom.hmod");Files.writeString(zoom,"broken");Service.repair(e);if(!Engine.sha(zoom).equals(Service.hashes.getProperty("zoom")))throw new Error();System.out.println("OK Reparatur");}
   System.out.println("OK "+p);
  }
  System.out.println(e.call("instance","list","--json"));
 }
}
