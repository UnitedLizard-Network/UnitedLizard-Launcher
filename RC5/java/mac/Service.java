import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.security.*;
import java.security.spec.*;
import java.util.*;
import java.util.zip.*;
import com.google.gson.*;
import static java.nio.file.Files.*;

final class Service {
 static final String[] CHANNELS={"Stable","Beta","Development"};
 static final String HOME="UnitedLizard.net";
 static final Path cache=Engine.root.resolve("updates");
 static final Properties hashes=new Properties();
 static {try(var in=Engine.resource("hashes.properties")){hashes.load(in);}catch(IOException ex){throw new ExceptionInInitializerError(ex);}}
 static final Path backups=Engine.root.resolve("sicherungen");
 static void backup(Engine e)throws Exception{
  if(!isDirectory(e.game()))return;
  var dir=createDirectories(backups.resolve(e.id()));
  Path tmp=createTempFile(dir,"save-",".tmp");
  try{
   try(var zip=new ZipOutputStream(newOutputStream(tmp))){
    for(String name:List.of("options.txt","horizon-mods.txt","horizon-options.txt","launcher.properties","horizon-mod-data/unitedlizard","config/unitedlizard")){
     var path=name.equals("launcher.properties")?Engine.root.resolve(name):e.game().resolve(name);
     if(!exists(path)||isSymbolicLink(path))continue;
     try(var paths=walk(path,3)){
      for(var file:paths.filter(x->isRegularFile(x,LinkOption.NOFOLLOW_LINKS)).toList()){
       if(!file.toRealPath().startsWith(Engine.root.toRealPath()))continue;
       var fn=file.getFileName().toString();
       if(!fn.endsWith(".txt")&&!fn.endsWith(".properties")&&!fn.endsWith(".bin")&&!fn.endsWith(".json")&&!fn.endsWith(".toml"))continue;
       if(size(file)>4194304)continue;
       var entry=new ZipEntry(Engine.root.relativize(file).toString().replace('\\','/'));entry.setTime(0L);zip.putNextEntry(entry);
       copy(file,zip);zip.closeEntry();
      }
     }
    }
   }
   String digest=Engine.sha(tmp);
   try(var items=list(dir)){
    var old=items.filter(x->x.getFileName().toString().matches("auto-[0-9]+-[a-f0-9]{64}\\.zip")).sorted(Comparator.reverseOrder()).toList();
    if(!old.isEmpty()&&old.get(0).toString().endsWith(digest+".zip"))return;
    Engine.replace(tmp,dir.resolve("auto-"+System.currentTimeMillis()+"-"+digest+".zip"));
    for(int i=6;i<old.size();i++)deleteIfExists(old.get(i));
   }
  }finally{deleteIfExists(tmp);}
 }
 static void restorePack(Engine e)throws Exception{
  try(var stream=new ZipInputStream(Engine.resource("packs/"+e.name()+".mrpack"))){
   for(ZipEntry en;(en=stream.getNextEntry())!=null;){
    String n=en.getName();
    if(!n.equals("overrides/options.txt")&&!n.matches("overrides/resourcepacks/[^/\\\\]+\\.zip"))continue;
    var file=e.game().resolve(n.substring(10));
    createDirectories(file.getParent());
    if(!exists(file,LinkOption.NOFOLLOW_LINKS))copy(stream,file);
   }
  }
 }
 static void repair(Engine e)throws Exception{
  backup(e);
  if(!isRegularFile(e.client())||!Engine.sha(e.client()).equals(hashes.getProperty(System.getProperty("ul.macArch"))))
   throw new IOException("Spielclient fehlt oder weicht ab. Bitte das passende Setup erneut ausführen.");
  if(isDirectory(e.game()))restorePack(e);
  e.ensure();restorePack(e);
  for(String k:Engine.mods.keySet())e.sync(k);
  deleteIfExists(e.marker());
 }
 static boolean configured(){return !Engine.read("feed.properties").isBlank() && Engine.read("feed.properties").contains("https://");}
 record Release(long serial,String news,Map<String,String> mods){}
 static Release verify(byte[] envelope,String channel,String pub)throws Exception{
  var env=JsonParser.parseString(new String(envelope,java.nio.charset.StandardCharsets.UTF_8)).getAsJsonObject();
  var base=Base64.getDecoder();byte[] raw=base.decode(env.get("payload").getAsString());
  var sig=Signature.getInstance("Ed25519");
  sig.initVerify(KeyFactory.getInstance("Ed25519").generatePublic(new X509EncodedKeySpec(base.decode(pub))));
  sig.update(raw);if(!sig.verify(base.decode(env.get("signature").getAsString())))throw new IOException("Updatesignatur ungültig");
  var data=JsonParser.parseString(new String(raw,java.nio.charset.StandardCharsets.UTF_8)).getAsJsonObject();
  if(!data.get("channel").getAsString().equals(channel)||!data.get("client").getAsString().equals(Engine.tag))throw new IOException("Update passt nicht zum Client");
  var files=data.getAsJsonObject("mods");var map=new TreeMap<String,String>();
  for(String key:files.keySet()){
   var hash=files.get(key).getAsString();
   if(!Engine.mods.has(key)||!hash.matches("[a-f0-9]{64}"))throw new IOException("Unbekanntes Modul");
   map.put(key,hash);
  }
  long serial=data.get("serial").getAsLong();if(serial<1)throw new IOException("Versionsnummer ungültig");
  return new Release(serial,data.get("news").getAsString(),Map.copyOf(map));
 }
 static byte[] download(URI uri,int max)throws Exception{
  if(!"https".equals(uri.getScheme())||uri.getHost()==null||uri.getUserInfo()!=null)throw new IOException("HTTPS erforderlich");
  var c=(javax.net.ssl.HttpsURLConnection)uri.toURL().openConnection();
  c.setInstanceFollowRedirects(false);c.setConnectTimeout(4000);c.setReadTimeout(10000);
  try{
   if(c.getResponseCode()!=200||c.getContentLengthLong()>max)throw new IOException("Download nicht verfügbar");
   try(var in=c.getInputStream()){var b=in.readNBytes(max+1);if(b.length>max)throw new IOException("Download zu groß");return b;}
  }finally{c.disconnect();}
 }
 static String update(Engine e,String channel,boolean online)throws Exception{
  e.release=Map.of();
  if(!configured())return "Lokaler Stand • keine Updatequelle eingerichtet";
  if(!Arrays.asList(CHANNELS).contains(channel))throw new IOException("Unbekannter Kanal");
  var p=new Properties();p.load(new StringReader(Engine.read("feed.properties")));
  var uri=URI.create(p.getProperty("url")+"/"+channel+"/");var key=p.getProperty("key");
  var current=createDirectories(cache).resolve(channel+".json");
  var old=exists(current)?verify(readAllBytes(current),channel,key):null;
  if(old!=null)e.release=old.mods();
  if(!online)return old==null?"Lokaler Stand":old.news();
  var blob=download(uri.resolve("release.json"),65536);
  var release=verify(blob,channel,key);
  if(old!=null && (release.serial()<old.serial()||release.serial()==old.serial()&&!release.equals(old)))throw new IOException("Veraltetes oder uneindeutiges Update");
  for(String sha:release.mods().values()){
   var target=cache.resolve(sha+".hmod");
   if(isRegularFile(target)&&Engine.sha(target).equals(sha))continue;
   var temp=createTempFile(cache,"mod",".tmp");
   try{
    write(temp,download(uri.resolve(sha+".hmod"),33554432));
    if(!Engine.sha(temp).equals(sha))throw new IOException("Paket beschädigt");
    Engine.replace(temp,target);
   }finally{deleteIfExists(temp);}
  }
  var tmp=createTempFile(cache,"manifest",".tmp");
  try{write(tmp,blob);Engine.replace(tmp,current);}finally{deleteIfExists(tmp);}
  e.release=release.mods();return release.news();
 }
 static void writeVar(DataOutputStream out,int v)throws IOException{
  while(v>=128){out.writeByte((v&127)|128);v>>>=7;}out.writeByte(v);
 }
 static int readVar(DataInputStream in)throws IOException{
  int n=0;for(int s=0;s<32;s+=7){int b=in.readUnsignedByte();n|=(b&127)<<s;if(b<128)return n;}
  throw new IOException("Statusformat ungültig");
 }
 static String status(String host,int port)throws Exception{
  try(Socket socket=new Socket()){
   socket.connect(new InetSocketAddress(host,port),2500);socket.setSoTimeout(2500);
   var packet=new ByteArrayOutputStream();var h=new DataOutputStream(packet);
   h.writeByte(0);writeVar(h,779);byte[] addr=host.getBytes(java.nio.charset.StandardCharsets.UTF_8);
   writeVar(h,addr.length);h.write(addr);h.writeShort(port);h.writeByte(1);
   var out=new DataOutputStream(socket.getOutputStream());writeVar(out,packet.size());packet.writeTo(out);
   out.write(new byte[]{1,0});out.flush();
   var in=new DataInputStream(socket.getInputStream());int len=readVar(in);
   if(len<2||len>262144)throw new IOException();
   var body=new DataInputStream(new ByteArrayInputStream(in.readNBytes(len)));
   if(readVar(body)!=0)throw new IOException();
   int n=readVar(body);if(n<1||n!=body.available())throw new IOException();
   var info=JsonParser.parseString(new String(body.readNBytes(n),java.nio.charset.StandardCharsets.UTF_8)).getAsJsonObject().getAsJsonObject("players");
   long t=System.nanoTime();out.writeByte(9);out.writeByte(1);out.writeLong(t);out.flush();
   if(readVar(in)!=9||readVar(in)!=1||in.readLong()!=t)throw new IOException();
   return info.get("online").getAsInt()+" / "+info.get("max").getAsInt()+" Spieler   •   "+Math.max(1,(System.nanoTime()-t)/1000000)+" ms";
  }
 }
}
