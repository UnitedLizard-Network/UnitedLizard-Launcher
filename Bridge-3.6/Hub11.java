package de.unitedlizard;
import java.io.*;
import java.util.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import org.bukkit.Bukkit;
import org.bukkit.entity.Player;
final class Hub11 {
 private final BridgePlugin bridge;
 private final Set<String> targets=new LinkedHashSet<>();
 Hub11(BridgePlugin plugin){bridge=plugin;}
 static List<String> parse(List<String> rows){
  return rows.stream().map(String::trim).filter(s->s.matches("[a-zA-Z0-9_-]{1,32}")).distinct().limit(8).toList();
 }
 void start(){
  Path f=bridge.getDataFolder().toPath().resolve("servers.txt");
  try{
   if(!Files.exists(f))Files.writeString(f,"# Ein freigegebener Proxy-Servername pro Zeile. Maximal acht.\n",StandardCharsets.UTF_8,StandardOpenOption.CREATE_NEW);
   targets.addAll(parse(Files.readAllLines(f,StandardCharsets.UTF_8)));
   if(!targets.isEmpty())Bukkit.getMessenger().registerOutgoingPluginChannel(bridge,"BungeeCord");
  }catch(IOException ex){bridge.getLogger().warning("Serverliste nicht lesbar");}
 }
 static byte[] connect(String target)throws IOException{
  var bytes=new ByteArrayOutputStream();try(var o=new DataOutputStream(bytes)){o.writeUTF("Connect");o.writeUTF(target);}return bytes.toByteArray();
 }
 boolean handle(Player p,String input){
  if(input.equals("info")){
   bridge.send(p,"servers11 "+String.join(",",targets));
   var friends=new StringJoiner(",");
   UUID owner=p.getUniqueId();
   for(Player q:Bukkit.getOnlinePlayers()){
    UUID id=q.getUniqueId();
    if(bridge.db.containsKey("friend."+owner+"."+id)&&bridge.db.containsKey("friend."+id+"."+owner)&&p.canSee(q)&&!bridge.db.containsKey("private."+id)&&!"Unsichtbar".equals(bridge.plus.status.get(id)))friends.add(q.getName());
   }
   String online=friends.toString();bridge.send(p,"online11 "+online.substring(0,Math.min(1900,online.length())));
   return false;
  }
  if(input.startsWith("switch11 ")){
   String dest=input.substring(9);
   if(!p.hasPermission("unitedlizard.switch")||!targets.contains(dest)){bridge.msg(p,"Server nicht verfügbar");return true;}
   try{p.sendPluginMessage(bridge,"BungeeCord",connect(dest));}catch(IOException ex){bridge.msg(p,"Serverwechsel fehlgeschlagen");}
   return true;
  }
  return false;
 }
}
