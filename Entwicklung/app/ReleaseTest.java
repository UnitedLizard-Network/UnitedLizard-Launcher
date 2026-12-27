import java.nio.file.*;
import java.util.*;
import java.io.*;
import java.net.*;
import java.util.zip.*;
import static java.nio.file.Files.*;
class ReleaseTest {
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
  if(System.getProperty("ul.home")==null)throw new IllegalStateException("Testprofil fehlt");
  var e=new Engine();var folder=createDirectories(e.game().resolve("horizon-mod-data/unitedlizard"));
  var macro=folder.resolve("key-0-0.txt");writeString(macro,"NOTIFY(ÄÖÜ)");
  writeString(e.game().resolve("options.txt"),"custom");Service.restorePack(e);check(readString(e.game().resolve("options.txt")).equals("custom"));
  check(isRegularFile(e.game().resolve("resourcepacks/UnitedLizard-Night.zip")));
  Service.backup(e);Service.backup(e);
  var saves=Service.backups.resolve(e.id());
  try(var entries=list(saves)){var a=entries.toList();check(a.size()==1);
   try(var archive=new ZipFile(a.get(0).toFile())){var item=archive.getEntry(Engine.root.relativize(macro).toString().replace('\\','/'));
    check(Arrays.equals(archive.getInputStream(item).readAllBytes(),readAllBytes(macro)));}}
  for(int i=0;i<9;i++){writeString(macro,"Test "+i);Service.backup(e);}
  try(var entries=list(saves)){check(entries.count()==7);}
  System.out.println("OK Sicherung, Rotation und Ressourcen");
  var pair=java.security.KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
  String key=Base64.getEncoder().encodeToString(pair.getPublic().getEncoded());
  var manifest=Feed.sign(pair.getPrivate(),"Stable",4,"Meldung",Map.of("zoom","0".repeat(64)));
  check(Service.verify(manifest,"Stable",key).serial()==4);
  try{Service.verify(manifest,"Beta",key);throw new AssertionError();}catch(IOException ok){}
  var doc=com.google.gson.JsonParser.parseString(new String(manifest)).getAsJsonObject();
  doc.addProperty("payload",Base64.getEncoder().encodeToString("{}".getBytes()));
  try{Service.verify(doc.toString().getBytes(),"Stable",key);throw new AssertionError();}catch(IOException ok){}
  var bad=Feed.sign(pair.getPrivate(),"Stable",5,"",Map.of("../zoom","a".repeat(64)));
  try{Service.verify(bad,"Stable",key);throw new AssertionError();}catch(IOException ok){}
  System.out.println("OK Signatur, Kanaltrennung, Manipulation, Modliste");
  try(var srv=new ServerSocket(0,1,InetAddress.getLoopbackAddress())){
   var t=Thread.startVirtualThread(()->{
    try(var socket=srv.accept()){
     var in=new DataInputStream(socket.getInputStream());var out=new DataOutputStream(socket.getOutputStream());
     in.skipNBytes(Service.readVar(in));check(in.readShort()==256);
     var payload="{\"players\":{\"online\":18,\"max\":64}}".getBytes();
     Service.writeVar(out,payload.length+2);out.writeByte(0);Service.writeVar(out,payload.length);out.write(payload);out.flush();
     out.write(in.readNBytes(10));out.flush();
    }catch(Exception x){throw new RuntimeException(x);}
   });
   check(Service.status(srv.getInetAddress().getHostAddress(),srv.getLocalPort()).startsWith("18 / 64"));t.join();
   System.out.println("OK Status und Ping über lokalen Testserver");
  }
 }
}
