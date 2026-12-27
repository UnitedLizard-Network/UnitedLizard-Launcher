import java.io.IOException;
import java.nio.file.*;
import java.util.*;
import java.security.*;
import java.security.spec.*;
import java.nio.charset.StandardCharsets;
import com.google.gson.*;
import static java.nio.file.Files.*;

// Offline release helper. The private key is never part of the launcher.
class Feed {
 static byte[] sign(PrivateKey key,String channel,long serial,String news,Map<String,String> mods)throws Exception{
  var obj=new JsonObject();obj.addProperty("client",Engine.tag);obj.addProperty("channel",channel);obj.addProperty("serial",serial);
  obj.addProperty("news",news);obj.add("mods",new Gson().toJsonTree(mods));
  byte[] bytes=obj.toString().getBytes(StandardCharsets.UTF_8);
  Signature sig=Signature.getInstance("Ed25519");sig.initSign(key);sig.update(bytes);
  var env=new JsonObject();var base=Base64.getEncoder();env.addProperty("payload",base.encodeToString(bytes));env.addProperty("signature",base.encodeToString(sig.sign()));
  return env.toString().getBytes(StandardCharsets.UTF_8);
 }
 public static void main(String[] args)throws Exception{
  if(args.length==2&&args[0].equals("keygen")){
   var pair=KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
   write(Path.of(args[1]),pair.getPrivate().getEncoded(),StandardOpenOption.CREATE_NEW);
   System.out.println("key="+Base64.getEncoder().encodeToString(pair.getPublic().getEncoded()));return;
  }
  if(args.length!=5||!Arrays.asList(Service.CHANNELS).contains(args[1]))throw new IllegalArgumentException("Feed KEY CHANNEL SERIAL NEWS.txt DEST");
  var key=KeyFactory.getInstance("Ed25519").generatePrivate(new PKCS8EncodedKeySpec(readAllBytes(Path.of(args[0]))));
  var dir=createDirectories(Path.of(args[4],args[1]));
  var mods=new TreeMap<String,String>();
  for(var k:Engine.mods.keySet()){
   var file=Path.of("builtin",k+".hmod");if(size(file)>33554432)throw new IOException("Mod zu groß");
   var hash=Engine.sha(file);mods.put(k,hash);copy(file,dir.resolve(hash+".hmod"),StandardCopyOption.REPLACE_EXISTING);
  }
  var manifest=sign(key,args[1],Long.parseLong(args[2]),readString(Path.of(args[3])),mods);
  if(manifest.length>65536)throw new IOException("Manifest zu groß");
  write(dir.resolve("release.json"),manifest);
 }
}
