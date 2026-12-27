import java.nio.file.*;
import java.util.*;
import java.io.*;
import java.util.function.*;
import java.nio.charset.StandardCharsets;
import com.google.gson.*;
import static java.nio.file.Files.*;

class Engine {
 static final boolean win=System.getProperty("os.name").startsWith("Windows");
 static final Path root=Path.of(System.getProperty("ul.home",win?System.getenv("LOCALAPPDATA")+"/UnitedLizardHorizon":System.getProperty("user.home")+"/.local/share/unitedlizard-horizon")).toAbsolutePath();
 static final Path app=Path.of(System.getProperty("ul.app",System.getProperty("java.class.path").split(File.pathSeparator)[0])).toAbsolutePath().getParent();
 static final Path exe=app.resolve(win?"horizon/horizon-launcher.exe":"horizon/horizon-launcher");
 static final String tag="nightly-2026-12-25-0342a42";
 static final String[] profiles={"Balanced","FPS","PvP","Qualitaet","Ultra"};
 static final String[] labels={"Balanced","Maximale FPS","PvP","Qualität","Ultra"};
 static final String[] detail={"12 / 8","8 / 5","10 / 6","16 / 10","24 / 12"};
 static final JsonObject mods=JsonParser.parseString(read("mods.json")).getAsJsonObject();
 static InputStream resource(String name){return Engine.class.getResourceAsStream("/"+name);}
 static String read(String name){try(var r=resource(name)){return new String(r.readAllBytes(),StandardCharsets.UTF_8);}catch(Exception x){throw new IllegalStateException(x);}}
 static void replace(Path from,Path to)throws Exception{move(from,to,StandardCopyOption.REPLACE_EXISTING);}
 volatile Process child;
 volatile String profile="Balanced";
 Consumer<String> status=System.out::println, info=System.out::println, login=System.out::println;
 String name(){return "UnitedLizard-B-"+profile;}
 String id(){return name().toLowerCase(Locale.ROOT);}
 Path game(){return root.resolve("horizon/instances/"+id());}
 Path marker(){return root.resolve("prepared-"+tag);}
 boolean ready(){return isRegularFile(game().resolve("options.txt")) && isRegularFile(marker());}
 ProcessBuilder command(String...args){
  var cmd=new ArrayList<String>();cmd.add(exe.toString());cmd.addAll(Arrays.asList(args));
  var pb=new ProcessBuilder(cmd).directory(root.toFile());var env=pb.environment();
  env.put("HORIZON_HOME",root.resolve("horizon").toString());
  env.put("HORIZON_LAUNCHER_HOME",root.resolve("engine").toString());
  env.put("HORIZON_LAUNCHER_NO_SELF_UPDATE","1");
  return pb;
 }
 String call(String...args)throws Exception{
  var pb=command(args);boolean auth=args.length>0&&args[0].equals("account"),play=args.length==0||args[0].equals("play");
  var err=new StringBuilder();var out=new StringBuilder();
  long started=System.nanoTime(); Process p=pb.start();child=p;p.getOutputStream().close();
  Thread t=Thread.startVirtualThread(()->{
   try(var lines=p.errorReader(StandardCharsets.UTF_8)){
    String l;while((l=lines.readLine())!=null){
     if(auth&&l.contains("enter the code ")){login.accept(l.substring(l.lastIndexOf(' ')+1));continue;}
     if(!auth&&!play){if(err.length()>2500)err.delete(0,1600);err.append(l).append('\n');}
    }
   }catch(IOException ignored){}
  });
  try(var lines=p.inputReader(StandardCharsets.UTF_8)){
   String l;while((l=lines.readLine())!=null)if(!play)out.append(l).append('\n');
   int code=p.waitFor();t.join();
   if(play||code!=0)report((play?"Spiel / Verwaltung":"Einrichtung")+" | Exit "+code+" | Dauer "+((System.nanoTime()-started)/1000000)+" ms");
   if(code!=0){
    if(!auth)info.accept(err.toString());
    throw new IOException(auth?"Anmeldung nicht abgeschlossen. Bitte erneut versuchen.":play?"Spiel beendet (Code "+code+"). Unter Einstellungen die Diagnose öffnen.":"Horizon konnte den Schritt nicht abschließen ("+args[0]+").");
   }
   return out.toString();
  }finally{child=null;}
 }
 JsonElement json(String...args)throws Exception{return JsonParser.parseString(call(args));}
 String account()throws Exception{
  var a=json("account","list","--json").getAsJsonObject();
  for(var v:a.getAsJsonArray("accounts"))if(v.getAsJsonObject().get("selected").getAsBoolean())return v.getAsJsonObject().get("name").getAsString();
  return "";
 }
 static String sha(Path p)throws Exception{
  var h=java.security.MessageDigest.getInstance("SHA-256");
  try(var stream=new java.security.DigestInputStream(newInputStream(p),h)){stream.transferTo(OutputStream.nullOutputStream());}
  return HexFormat.of().formatHex(h.digest());
 }
 interface Source{InputStream get()throws Exception;}
 static boolean install(Path path,String wanted,Source src)throws Exception{
  if(isSymbolicLink(path))throw new IOException("Symbolischer Link im Modordner");
  String previous=exists(path)?sha(path):"";
  if(wanted.equals(previous))return false;
  Path tmp=createTempFile(path.getParent(),"ul-",".tmp");
  try{
   try(var in=src.get()){copy(in,tmp,StandardCopyOption.REPLACE_EXISTING);}
   if(!sha(tmp).equals(wanted))throw new IOException("Prüfsumme falsch für "+path.getFileName());
   if(!previous.isEmpty()){
    var backup=path.getParent().getParent().resolve(path.getFileName()+"-"+previous+".bak");
    if(!exists(backup))copy(path,backup);
   }
   try{move(tmp,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);}
   catch(AtomicMoveNotSupportedException x){replace(tmp,path);}
   return true;
  }finally{deleteIfExists(tmp);}
 }
 static void report(String event){
  try{
   var dir=createDirectories(root.resolve("diagnose"));
   var f=dir.resolve("start.log");
   if(exists(f)&&size(f)>131072)replace(f,dir.resolve("vorher.log"));
   writeString(f,java.time.Instant.now()+" "+System.getProperty("os.name")+" Java "+Runtime.version()+" "+event+System.lineSeparator(),StandardOpenOption.CREATE,StandardOpenOption.APPEND);
  }catch(Exception ignored){}
 }
 Path client(){return root.resolve("engine/versions/"+tag+"/horizon-client"+(win?".exe":""));}
 void ensure()throws Exception{
  createDirectories(root);
  status.accept("Profil sichern");Service.backup(this);
  status.accept("Horizon prüfen");
  if(!isRegularFile(exe))throw new IOException("Horizon fehlt. Bitte das Setup erneut ausführen.");
  if(!isRegularFile(client())||!isRegularFile(root.resolve("engine/versions/"+tag+"/.installed")))throw new IOException("Spielclient fehlt. Bitte das Setup erneut ausführen.");
  status.accept("Profil einrichten");
  boolean found=false;
  for(var v:json("instance","list","--json").getAsJsonArray()){
   var obj=v.getAsJsonObject();
   if(id().equals(obj.get("id").getAsString())){
    if(!name().equals(obj.get("name").getAsString())||!game().equals(Path.of(obj.get("home").getAsString())))throw new IOException("Profilname bereits vergeben.");
    found=true;
   }
  }
  if(!found){
   Path pack=root.resolve(name()+".mrpack");
   try(var stream=resource("packs/"+pack.getFileName())){
    copy(stream,pack,StandardCopyOption.REPLACE_EXISTING);
    var imported=json("instance","import",pack.toString(),"--json").getAsJsonObject();
    if(!id().equals(imported.get("id").getAsString()))throw new IOException("Profil konnte nicht eindeutig zugeordnet werden.");
   }finally{deleteIfExists(pack);}
  }
  call("instance","select",id());
  if(!isRegularFile(game().resolve("options.txt")))throw new IOException("Profil unvollständig.");
  Path servers=game().resolve("servers.dat");
  if(!exists(servers,LinkOption.NOFOLLOW_LINKS)){
   var bytes=new ByteArrayOutputStream();
   try(var out=new DataOutputStream(bytes)){
    out.writeByte(10);out.writeUTF("");out.writeByte(9);out.writeUTF("servers");out.writeByte(10);out.writeInt(1);
    out.writeByte(8);out.writeUTF("name");out.writeUTF("UnitedLizard Network");
    out.writeByte(8);out.writeUTF("ip");out.writeUTF("UnitedLizard.net");
    out.writeByte(0);out.writeByte(0);
   }
   write(servers,bytes.toByteArray(),StandardOpenOption.CREATE_NEW);
  }
  builtins("");
  for(Visual v:visuals)try{provide(v);}catch(Exception ex){
   report("Grafikpaket "+v.name()+" nicht bereit: "+ex.getClass().getSimpleName());
   status.accept("Paket nicht verfügbar – erneuter Versuch beim nächsten Start");
  }
 }

 record Visual(String folder,String name,String url,String hash){}
 static final Visual[] visuals={new Visual("resourcepacks","FreshAnimations_v1.11.3_26.1+.zip","https://cdn.modrinth.com/data/50dA9Sha/versions/2xpwnIdv/FreshAnimations_v1.11.3_26.1%2B.zip","5bfd33ea9e9bcb919ce5da89929b64556c79a6a57be1a3d4a96072a5e92c8383"),new Visual("shaderpacks","ComplementaryReimagined_r5.10.1.zip","https://cdn.modrinth.com/data/HVnmMxH1/versions/fokAwHpM/ComplementaryReimagined_r5.10.1.zip","f40440916515ce17ce51f86a974b3fcbf40b29a776138ab2d31d3a2a6cc5a928")};
 // Horizon reads per-pack overrides next to the original archive. Apply once per instance.
 void matteLeaves(Path pack)throws Exception{
  var done=game().resolve(".ul-matte-leaves-r5101");
  if(exists(done,LinkOption.NOFOLLOW_LINKS))return;
  Path options=pack.resolveSibling(pack.getFileName()+".txt");
  if(isSymbolicLink(options))throw new IOException("Symbolischer Link bei Shaderoptionen");
  boolean existing=exists(options);
  var lines=existing?readAllLines(options):new ArrayList<String>();
  int sharp=2;
  for(String line:lines){
   var pair=line.split("=",2);
   if(pair.length==2&&pair[0].trim().equals("IMAGE_SHARPENING")){
    try{sharp=Math.clamp(Integer.parseInt(pair[1].trim()),0,2);}catch(NumberFormatException ignored){}
   }
  }
  lines.removeIf(line->{
   int eq=line.indexOf('=');
   if(eq<0)return false;
   String name=line.substring(0,eq).trim();
   return name.equals("BLOCK_REFLECT_QUALITY")||name.equals("IMAGE_SHARPENING");
  });
  lines.add("BLOCK_REFLECT_QUALITY=0");
  lines.add("IMAGE_SHARPENING="+sharp);
  if(existing){
   var backup=game().resolve(options.getFileName()+"-"+sha(options)+".bak");
   if(!exists(backup,LinkOption.NOFOLLOW_LINKS))copy(options,backup);
   if(isSymbolicLink(backup)||mismatch(options,backup)!=-1)throw new IOException("Shader-Sicherung fehlgeschlagen");
  }
  var tmp=createTempFile(options.getParent(),"ul-leaves-",".tmp");
  try{
   write(tmp,lines);
   try{move(tmp,options,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);}
   catch(AtomicMoveNotSupportedException x){replace(tmp,options);}
   writeString(done,"1",StandardOpenOption.CREATE_NEW);
  }finally{deleteIfExists(tmp);}
 }
 void provide(Visual v)throws Exception{
  var dest=createDirectories(game().resolve(v.folder())).resolve(v.name());
  if(!isRegularFile(dest)||!sha(dest).equals(v.hash())){
   status.accept("Grafikpaket einrichten • "+v.name());
   var cache=createDirectories(root.resolve("visual-cache")).resolve(v.hash()+".zip");
   install(cache,v.hash(),()->{
    var c=java.net.URI.create(v.url()).toURL().openConnection();
    c.setRequestProperty("User-Agent","UnitedLizard/1.1 (+https://unitedlizard.net)");
    c.setConnectTimeout(6000);c.setReadTimeout(12000);
    return c.getInputStream();
   });
   install(dest,v.hash(),()->newInputStream(cache));
  }
  if(v.folder().equals("shaderpacks")&&v.name().equals("ComplementaryReimagined_r5.10.1.zip"))matteLeaves(dest);
  if(!v.folder().equals("resourcepacks"))return;
  var marker=game().resolve(".ul-fresh-default");
  if(exists(marker))return;
  var path=game().resolve("options.txt");
  var lines=readAllLines(path);
  int pos=-1;
  for(int i=0;i<lines.size();i++)if(lines.get(i).startsWith("resourcePacks:"))pos=i;
  var list=JsonParser.parseString(pos<0?"[\"vanilla\"]":lines.get(pos).substring(14)).getAsJsonArray();
  boolean found=false;
  for(var entry:list)if(entry.getAsString().toLowerCase(Locale.ROOT).replace(" ","").contains("freshanimations"))found=true;
  if(!found){
   list.add("file/"+v.name());
   String value="resourcePacks:"+list;
   if(pos<0)lines.add(value);else lines.set(pos,value);
   var tmp=createTempFile(game(),"ul-options-",".tmp");
   try{write(tmp,lines);replace(tmp,path);}finally{deleteIfExists(tmp);}
  }
  writeString(marker,"1",StandardOpenOption.CREATE_NEW);
 }
 void prepare()throws Exception{
  if(!isRegularFile(marker())){
   status.accept("Minecraft-Ressourcen vorbereiten");
   try{call("prepare","--version",tag);}
   catch(IOException missing){status.accept("Minecraft von Mojang laden");call("prepare","--version",tag,"--download");}
   writeString(marker(),tag);
  }
 }
 // Only Horizon's public profile metadata is needed, never the authentication store.
 void previewSkin() {
  try {
   Path folder=game().resolve("horizon-mod-data/unitedlizard");
   if(isSymbolicLink(folder.getParent())||isSymbolicLink(folder))return;
   createDirectories(folder);
   Path out=folder.resolve("profile36.bin");
   deleteIfExists(out);
   var profiles=JsonParser.parseString(readString(root.resolve("engine/accounts.json"))).getAsJsonObject();
   String uuid=profiles.get("selected").getAsString();
   for(var item:profiles.getAsJsonArray("accounts")){
    var profile=item.getAsJsonObject();
    if(!uuid.equals(profile.get("uuid").getAsString()))continue;
    var skin=profile.getAsJsonArray("skin");
    String url=skin.get(0).getAsString().replaceFirst("^http:","https:");
    if(!url.matches("https://textures[.]minecraft[.]net/texture/[a-fA-F0-9]{32,64}"))return;
    String key=HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-1").digest(url.getBytes(StandardCharsets.UTF_8)));
    var file=root.resolve("engine/profile-heads/"+key+".png");
    byte[] png;
    if(isRegularFile(file,LinkOption.NOFOLLOW_LINKS)&&size(file)<262144)png=readAllBytes(file);
    else {
     var c=(javax.net.ssl.HttpsURLConnection)java.net.URI.create(url).toURL().openConnection();
     c.setConnectTimeout(1800);c.setReadTimeout(1800);c.setInstanceFollowRedirects(false);
     try{if(c.getResponseCode()!=200)return;
      try(var input=c.getInputStream()){png=input.readNBytes(262145);}
     }finally{c.disconnect();}
    }
    var data=skinPixels(png,"slim".equals(skin.get(1).getAsString()));
    Path tmp=createTempFile(folder,"preview-",".tmp");
    try{write(tmp,data);move(tmp,out,StandardCopyOption.REPLACE_EXISTING);}finally{deleteIfExists(tmp);}
    return;
   }
  }catch(Exception unavailable){report("Skin-Vorschau wartet auf den Spielclient");}
 }
 static byte[] skinPixels(byte[] png,boolean slim)throws IOException{
  var buf=java.nio.ByteBuffer.wrap(png);
  if(png.length<33||png.length>262144||buf.getLong(0)!=0x89504e470d0a1a0aL||buf.getInt(16)!=64||(buf.getInt(20)!=64&&buf.getInt(20)!=32))throw new IOException();
  var im=javax.imageio.ImageIO.read(new ByteArrayInputStream(png));
  if(im==null||im.getWidth()!=64||im.getHeight()!=buf.getInt(20))throw new IOException();
  boolean old=im.getHeight()==32;
  var rgba=new byte[16385];rgba[0]=(byte)(slim&&!old?1:0);
  for(int y=0;y<64;y++)for(int x=0;x<64;x++){
   int c=y<im.getHeight()?im.getRGB(x,y):0;
   if(old&&y>=48&&x>=16&&x<48){
    int u=x%16;
    int mirrored=y<52?(u/4)*4+3-u%4:u<12?11-u:27-u;
    c=im.getRGB((x>=32?40:0)+mirrored,y-32);
   }
   if((y<16&&x<32)||(y>=16&&y<32)||(y>=48&&x>=16&&x<48))c|=0xff000000;
   int i=1+4*(64*y+x);
   rgba[i]=(byte)(c>>16);rgba[i+1]=(byte)(c>>8);rgba[i+2]=(byte)c;rgba[i+3]=(byte)(c>>>24);
  }
  return rgba;
 }
 void play(boolean join)throws Exception{
  previewSkin();
  status.accept("Spiel wird ausgeführt");
  if(join)call("play","--instance",id(),"--server","UnitedLizard.net");
  else call("play","--instance",id());
 }
 static final Set<String> overlays=Set.of("fps_overlay","coords_hud","keystrokes");
 boolean legacyDefaults(List<String> lines){
  return !exists(game().resolve(".ul-hud-11"))&&overlays.stream().allMatch(k->lines.contains("mod."+k+":true"));
 }
 boolean enabled(String key){
  try{
   var lines=readAllLines(game().resolve("horizon-mods.txt"));
   if(overlays.contains(key))return !legacyDefaults(lines)&&lines.contains("mod."+key+":true")&&!lines.contains("mod."+key+":false");
   return !lines.contains("mod."+key+":false");
  }catch(IOException x){return !overlays.contains(key);}
 }
 Map<String,String> release=Map.of();
 void sync(String k)throws Exception{
  var target=createDirectories(game().resolve("horizon-mods")).resolve(k+".hmod");
  var hash=release.get(k);
  if(hash!=null)install(target,hash,()->newInputStream(Service.cache.resolve(hash+".hmod")));
  else install(target,Service.hashes.getProperty(k),()->resource("builtin/"+target.getFileName()));
 }
 void builtins(String toggle)throws Exception{
  var dir=createDirectories(game().resolve("horizon-mods"));
  Path cfg=game().resolve("horizon-mods.txt");
  var lines=exists(cfg)?readAllLines(cfg):new ArrayList<String>();
  if(legacyDefaults(lines))lines.removeIf(line->overlays.stream().anyMatch(k->line.equals("mod."+k+":true")));
  for(String k:mods.keySet()){
   Path path=dir.resolve(k+".hmod");
   if(!exists(path)||size(path)==0||k.equals("unitedlizard")||release.containsKey(k)||Service.configured())sync(k);
   String prefix="mod."+k+":";
   if(k.equals(toggle)){boolean on=enabled(k);lines.removeIf(s->s.startsWith(prefix));lines.add(prefix+!on);}
   else if(lines.stream().noneMatch(s->s.startsWith(prefix)))lines.add(prefix+!overlays.contains(k));
  }
  if(!exists(cfg)||!lines.equals(readAllLines(cfg))){
   var tmp=createTempFile(game(),"ul-",".tmp");try{write(tmp,lines);replace(tmp,cfg);}finally{deleteIfExists(tmp);}
  }
  Path marker=game().resolve(".ul-hud-11");
  if(!exists(marker,LinkOption.NOFOLLOW_LINKS))writeString(marker,"1",StandardOpenOption.CREATE_NEW);
 }
}
