package de.unitedlizard;
import java.util.*;
import org.bukkit.*;
import org.bukkit.entity.Player;

// All mutations run on the server thread. Each subscriber has its own visibility set.
final class CosmeticSync {
 private final BridgePlugin bridge;
 private int clock;
 private record Active(long code,int time){}
 record Outfit(UUID uuid,long code){}
 private final Map<UUID,Active> active=new HashMap<>();
 private final Map<UUID,Map<Integer,Outfit>> known=new HashMap<>();
 CosmeticSync(BridgePlugin b){bridge=b;}
 static boolean valid(long n){
  int breed=(int)(n>>1)&31,back=(int)(n>>6)&31,head=(int)(n>>11)&31;
  int fx=(int)(n>>16)&63,feet=(int)(n>>22)&63,buddy=(int)(n>>28)&63;
  return n>>>40==65536 && (breed==0||breed>=10&&breed<=17)
   && (back<=4||back>=18&&back<=22||back>=28)
   && (head==0||head==5||head==6||head==8||head==9||head>=23&&head<=27)
   && (fx==0||fx==7||fx>=32&&fx<=35)
   && (feet==0||feet>=36&&feet<=38) && (buddy==0||buddy>=39&&buddy<=42)
   && ((n>>34)&7)<6 && ((n>>38)&3)<3;
 }
 void accept(UUID id,String payload){
  Active old=active.get(id);
  if(old!=null&&old.time==clock||!payload.matches("[0-9]{17}"))return;
  long n=Long.parseLong(payload);
  if(valid(n))active.put(id,new Active(n,clock));
 }
 void quit(UUID id){active.remove(id);known.remove(id);}
 static List<String> delta(Map<Integer,Outfit> old,Map<Integer,Outfit> now,boolean snapshot){
  List<String> result=new ArrayList<>();
  for(int id:old.keySet())if(!now.containsKey(id))result.add("hide36 "+id);
  now.forEach((id,item)->{
   if(snapshot||!item.equals(old.get(id)))result.add("look36 "+id+" "+item.uuid+" "+item.code);
  });
  return result;
 }
 void tick(){
  clock++;
  Map<Player,Map<Integer,Outfit>> views=new HashMap<>();
  for(Player p:Bukkit.getOnlinePlayers()){
   UUID id=p.getUniqueId();
   if(!p.hasPermission("unitedlizard.use")||!p.getListeningPluginChannels().contains(BridgePlugin.CHANNEL)){quit(id);continue;}
   Active a=active.get(id);
   if(a!=null&&clock-a.time>45){quit(id);a=null;}
   if(clock%10==0||a==null&&clock%4==1)
    p.sendPluginMessage(bridge,BridgePlugin.CHANNEL,Codec.encode("ready36"));
   if(a!=null)views.put(p,new HashMap<>());
  }
  for(Player p:views.keySet()){
   if(p.isInvisible()||p.getGameMode()==GameMode.SPECTATOR)continue;
   UUID id=p.getUniqueId();
   Outfit item=new Outfit(id,active.get(id).code);
   for(Player viewer:p.getTrackedBy()){
    var v=views.get(viewer);
    if(v!=null&&viewer!=p&&viewer.getWorld()==p.getWorld()&&viewer.canSee(p)&&v.size()<256)
     v.put(p.getEntityId(),item);
   }
  }
  views.forEach((viewer,now)->{
   var old=known.put(viewer.getUniqueId(),now);
   for(String line:delta(old==null?Map.of():old,now,clock%20==0))
    viewer.sendPluginMessage(bridge,BridgePlugin.CHANNEL,Codec.encode(line));
  });
 }
}
