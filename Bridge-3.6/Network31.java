package de.unitedlizard;
import java.util.*;
import java.util.function.Consumer;
import org.bukkit.*;
import org.bukkit.entity.*;
import org.bukkit.event.*;
import org.bukkit.event.entity.*;
import org.bukkit.event.player.*;
class Network31 implements Listener,UnitedAPI{
 final BridgePlugin b;
 Network31(BridgePlugin plugin){b=plugin;}
 final Map<UUID,String> versions=new HashMap<>();
 final Map<UUID,Consumer<String>> pending=new HashMap<>();
 final Map<UUID,UUID> requests=new HashMap<>();
 final Map<UUID,Match> games=new HashMap<>();
 final Map<UUID,Long> cooldown=new HashMap<>();
 final Set<UUID> votes=new HashSet<>();
 int yes,no;
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void eat(PlayerItemConsumeEvent e){
  var p=e.getPlayer();if(!b.linked(p)||!p.hasPermission("unitedlizard.combat"))return;
  String type=e.getItem().getType().name();if(type.equals("GOLDEN_APPLE")||type.equals("ENCHANTED_GOLDEN_APPLE"))b.send(p,"fight32 apple");
 }
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void thrown(ProjectileLaunchEvent e){
  if(e.getEntity() instanceof EnderPearl pearl&&pearl.getShooter() instanceof Player p&&p.hasPermission("unitedlizard.combat"))b.send(p,"fight32 pearl");
 }
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void block(EntityDamageByEntityEvent e){
  if(e.getEntity() instanceof Player p&&p.isBlocking()&&e.getFinalDamage()==0&&e.getDamage()>0&&p.hasPermission("unitedlizard.combat"))b.send(p,"fight32 block");
 }
 final Set<UUID> ready=new HashSet<>(),share=new HashSet<>();
 final Map<UUID,Integer> wear=new HashMap<>();
 final Map<String,java.util.function.BiConsumer<Player,Player>> actions=new LinkedHashMap<>();
 public void registerAction(String name,java.util.function.BiConsumer<Player,Player> handler){
  if(!name.matches("[a-zA-Z0-9_-]{1,18}")||actions.size()>=12)throw new IllegalArgumentException();
  actions.put(name,Objects.requireNonNull(handler));
 }
 public void card(Player p,String label,int value,int total){b.send(p,"card32 "+Math.max(0,value)+" "+Math.max(1,total)+" "+clean(label,48));}
 public void scene(Player p,String name){if(Set.of("PvP","Bauen","Lobby","Survival","Foto","AFK","Event","Support").contains(name))b.send(p,"scene32 "+name);}
 final String[] badge={"","Team","Builder","Veteran","Champion","Architekt","Legende","Supporter","Beta"};
 boolean earned(Player p,int i){
  String k="score."+p.getUniqueId()+".";
  return switch(i){case 0->true;case 1->b.staff(p);case 2->p.hasPermission("unitedlizard.builder");case 3->b.plus.value(k+"active")>=360000;case 4->b.plus.value(k+"wins")>=10;case 5->b.plus.value(k+"placed")>=10000;case 6->b.plus.xp(p.getUniqueId())>=10000;case 7,8->p.hasPermission("unitedlizard.badge."+i);default->false;};
 }
 void status(Player p){
  UUID u=p.getUniqueId();StringBuilder data=new StringBuilder(),titles=new StringBuilder(),ids=new StringBuilder();
  for(int j=0;j<badge.length;j++)if(earned(p,j))ids.append(j).append(',');
  b.send(p,"badge32 "+ids);
  b.send(p,"actions32 "+(b.staff(p)?"staff":"user")+","+String.join(",",actions.keySet().stream().filter(n->p.hasPermission("unitedlizard.action."+n)).toList()));
  for(Player q:Bukkit.getOnlinePlayers()){
   if(!p.canSee(q)||!b.linked(q))continue;UUID v=q.getUniqueId();
   int i=Integer.parseInt(b.db.getProperty("title32."+v,"0"));
   if(titles.length()>1650){b.send(p,"titles32 "+titles);titles.setLength(0);}
   titles.append(q.getName()).append(',').append(earned(q,i)?i:0).append(',').append(wear.getOrDefault(v,0)).append('|');
   if(b.same(u,v)&&data.length()<1450&&q.canSee(p)){
    data.append(q.getName()).append(ready.contains(v)?" ✓":" …");
    if(b.getConfig().getBoolean("partyVitals")&&share.contains(u)&&share.contains(v)&&p.getWorld()==q.getWorld()&&p.hasLineOfSight(q))data.append("  ").append((int)Math.ceil(q.getHealth())).append(" HP  ").append((int)p.getLocation().distance(q.getLocation())).append(" m");
    data.append("|");
   }
  }
  b.send(p,"titles32 "+titles);b.send(p,"group32 "+data);
 }
 void remember(Player p){
  UUID u=p.getUniqueId(),owner=b.parties.getOrDefault(u,u);
  if(!u.equals(owner)&&!b.db.containsKey("friend."+u+"."+owner)){alert(p,"Erst mit der Gruppenleitung anfreunden");return;}
  b.db.setProperty("remember32."+u,owner.toString());b.save();alert(p,"Gruppe gespeichert");
 }
 void reconnect(Player p){
  UUID u=p.getUniqueId();String key="remember32."+u;
  if(!b.db.containsKey(key)||b.parties.containsKey(u)||b.parties.containsValue(u))return;
  UUID owner=UUID.fromString(b.db.getProperty(key));if(owner.equals(u)||b.parties.containsKey(owner))return;
  Player q=Bukkit.getPlayer(owner);if(!b.linked(q)||!p.canSee(q)||!q.canSee(p))return;
  if(!owner.toString().equals(b.db.getProperty("remember32."+owner))||!b.db.containsKey("friend."+u+"."+owner)||!b.db.containsKey("friend."+owner+"."+u))return;
  b.parties.put(u,owner);alert(p,"Gruppe von "+q.getName()+" wiederhergestellt");alert(q,p.getName()+" ist wieder in der Gruppe");
 }
 void ranks(Player p){
  StringJoiner j=new StringJoiner("|");Bukkit.getOnlinePlayers().stream().filter(q->b.linked(q)&&p.canSee(q))
    .sorted(Comparator.comparingLong((Player q)->-b.plus.value("score."+q.getUniqueId()+".games32")))
    .limit(25).forEach(q->j.add(q.getName()+" · "+b.plus.value("score."+q.getUniqueId()+".games32")+" Siege"));
  b.send(p,"score32 "+j);
 }
 boolean more(Player p,String cmd,String[] a){
  UUID u=p.getUniqueId();String arg=a.length>1?a[1]:"";
  switch(cmd){
   case "remember32"->remember(p);
   case "forget32"->{forget(u);b.save();alert(p,"Gruppenspeicher entfernt");}
   case "ranking32"->{ranks(p);return true;}
   case "wear32"->{int n=Integer.parseInt(arg);if(n>=0&&n<60)wear.put(u,n);}
   case "title32"->{int n=Integer.parseInt(arg);if(earned(p,n)){b.db.setProperty("title32."+u,arg);b.save();}else alert(p,"Titel noch gesperrt");}
   case "ready32"->{if(!ready.remove(u))ready.add(u);}
   case "share32"->{if("1".equals(arg))share.add(u);else share.remove(u);}
   case "count32"->{if(b.parties.containsKey(u)&&!b.db.containsKey("mod."+b.parties.get(u)+"."+u))return true;
    if(System.currentTimeMillis()-cooldown.getOrDefault(u,0L)<11000)return true;cooldown.put(u,System.currentTimeMillis());
    for(Player q:Bukkit.getOnlinePlayers())if(b.same(u,q.getUniqueId())&&p.canSee(q)&&q.canSee(p))b.send(q,"card32 10 10 Gruppenstart");}
   case "action32"->{if(a.length==3&&actions.containsKey(arg)&&p.hasPermission("unitedlizard.action."+arg)){
    Player q=Bukkit.getPlayerExact(a[2]);if(q!=null&&q.canSee(p)&&p.canSee(q))actions.get(arg).accept(p,q);}return true;}
   case "status32"->{status(p);return true;}
   default->{return false;}
  }
  status(p);
  return true;
 }
 static class Match{
  UUID x,o;String board=".........";int turn;
  Match(UUID a,UUID b){x=a;o=b;}
  String play(UUID u,int pos){
   if(!(turn%2==0?x:o).equals(u)||pos<0||pos>=9||board.charAt(pos)!='.')return null;
   char c=turn++%2==0?'X':'O';board=board.substring(0,pos)+c+board.substring(pos+1);
   for(var line:new String[]{"012","345","678","036","147","258","048","246"})if(line.chars().allMatch(i->board.charAt(i-48)==c))return c+" gewinnt";
   return turn==9?"Remis":(turn%2==0?"X":"O")+" ist dran";
  }
 }
 public String version(Player p){return versions.getOrDefault(p.getUniqueId(),"–");}
 public void alert(Player p,String text){b.msg(p,clean(text,160));}
 public void ask(Player p,String text,Consumer<String> callback){if(!b.linked(p))return;pending.put(p.getUniqueId(),callback);b.send(p,"prompt "+clean(text,120));Bukkit.getScheduler().runTaskLater(b,()->pending.remove(p.getUniqueId(),callback),1200);}
 public boolean allowed(Player p,String feature){return !b.getConfig().getStringList("disabled."+p.getWorld().getName()).contains(feature)||p.hasPermission("unitedlizard.bypass");}
 public void balance(Player p,String currency,double amount){if(Double.isFinite(amount))b.send(p,"funds "+clean(currency,18).replace(" ","_")+" "+amount);}
 static String clean(String s,int n){s=s.replaceAll("[|\\p{Cntrl}]"," ");return s.substring(0,Math.min(n,s.length()));}
 void start(){
  var c=b.getConfig();c.addDefault("balance.Coins","%vault_eco_balance%");c.addDefault("balance.Tokens","%unitedlizard_tokens%");
  c.addDefault("partyVitals",false);c.addDefault("scenes.world","Survival");c.addDefault("poll","Soll es einen Bauwettbewerb geben?");c.addDefault("banner","UnitedLizard.net");c.addDefault("countdown",0L);
  c.addDefault("disabled.world",List.of());c.addDefault("menu",List.of("Profil","Ziele","Markt"));c.addDefault("recommended","3.4.0");if(java.util.Set.of("3.1.0","3.2.0","3.3.0").contains(c.getString("recommended","")))c.set("recommended","3.4.0");c.options().copyDefaults(true);b.saveConfig();
  Bukkit.getScheduler().runTaskTimer(b,()->{for(Player p:Bukkit.getOnlinePlayers())if(versions.containsKey(p.getUniqueId()))refresh(p);},100,200);
 }
 void refresh(Player p){
  if(!b.linked(p))return;var c=b.getConfig();
  reconnect(p);status(p);scene(p,c.getString("scenes."+p.getWorld().getName(),"Survival"));StringJoiner disabled=new StringJoiner(",");
  for(String f:new String[]{"camera","pings","damage","build","nametags","games"})if(!allowed(p,f))disabled.add(f);
  b.send(p,"rules "+disabled.toString());b.send(p,"board "+clean(c.getString("banner","UnitedLizard"),42)+"|"+clean(c.getString("poll",""),80)+"|"+yes+"|"+no+"|"+c.getLong("countdown")+"|"+clean(String.join(",",c.getStringList("menu")),150)+"|"+c.getString("recommended","3.4.0"));
  var section=c.getConfigurationSection("balance");
  if(section!=null)for(String k:section.getKeys(false))try{balance(p,k,Double.parseDouble(b.expansion(p,section.getString(k,""),"")));}catch(NumberFormatException ignored){}
  var list=new StringJoiner("|");for(Player q:Bukkit.getOnlinePlayers())if(p.canSee(q)){
   String rank=b.expansion(q,"%luckperms_primary_group_name%",b.staff(q)?"Team":"Spieler");
   String data=q.getName()+" "+clean(rank,18).replace(" ","_")+" "+q.getGameMode().name()+" "+(b.plus.xp(q.getUniqueId())/500+1)+" "+(b.staff(p)?version(q):b.linked(q)?"UL":"–");
   if(list.length()+data.length()>1800){b.send(p,"rows "+list);list=new StringJoiner("|");}list.add(data);
  }b.send(p,"rows "+list);
 }
 @EventHandler public void world(PlayerChangedWorldEvent e){if(versions.containsKey(e.getPlayer().getUniqueId()))refresh(e.getPlayer());}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void revive(EntityResurrectEvent e){if(e.getEntity() instanceof Player p&&e.getHand()!=null)b.send(p,"combat31 pop");}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void hit(EntityDamageByEntityEvent e){
  if(e.getFinalDamage()<=0)return;
  if(e.getEntity() instanceof Player p&&b.linked(p)&&p.hasPermission("unitedlizard.combat")&&allowed(p,"damage")&&p.canSee(e.getDamager())){
   var v=e.getDamager().getLocation().subtract(p.getLocation());b.send(p,"combat31 dir "+Math.round(Math.toDegrees(Math.atan2(-v.getX(),v.getZ()))));
  }
  if(e.getDamager() instanceof Player p&&e.isCritical()&&b.linked(p)&&p.hasPermission("unitedlizard.combat"))b.send(p,"combat31 crit");
 }
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void death(PlayerDeathEvent e){
  var p=e.getEntity();var q=p.getKiller();b.send(p,"combat31 death");
  if(q!=null&&q!=p&&b.linked(q)&&b.linked(p)&&q.canSee(p))b.send(q,"combat31 kill "+p.getName());
 }
 void leave(UUID u){wear.remove(u);share.remove(u);ready.remove(u);versions.remove(u);pending.remove(u);requests.remove(u);requests.values().removeIf(u::equals);cooldown.remove(u);end(u);}
 void end(UUID u){Match m=games.remove(u);if(m!=null){games.remove(m.x);games.remove(m.o);}}
 void forget(UUID u){
  b.db.remove("remember32."+u);
  b.db.entrySet().removeIf(e->e.getKey().toString().startsWith("remember32.")&&e.getValue().equals(u.toString()));
 }
 boolean handle(Player p,String text){
  String[] a=text.split(" ",3);String cmd=a[0],arg=a.length>1?a[1]:"";UUID u=p.getUniqueId();
  if(cmd.endsWith("32")&&more(p,cmd,a))return true;
  if(cmd.equals("leave")){forget(u);b.save();ready.remove(u);share.remove(u);}
  if(cmd.equals("join")&&b.invites.containsKey(u)){UUID v=b.invites.get(u);if(b.db.containsKey("friend."+u+"."+v)&&Bukkit.getPlayer(v)!=null){forget(u);b.save();ready.remove(u);share.remove(u);}}
  if(cmd.equals("remove")){Player v=Bukkit.getPlayerExact(arg);if(v!=null){String id=v.getUniqueId().toString();b.db.remove("remember32."+u,id);b.db.remove("remember32."+id,u.toString());}}
  if(cmd.equals("mark")&&!allowed(p,"pings"))return true;
  switch(cmd){
   case "client31"->{if(arg.matches("[0-9.]{3,15}")&&!versions.containsKey(u)){versions.put(u,arg);refresh(p);}}
   case "answer31"->{var callback=pending.remove(u);if(callback!=null)callback.accept(text.substring(cmd.length()).trim());}
   case "vote31"->{if(!Set.of("yes","no").contains(arg))return true;if(votes.add(u)){if(arg.equals("yes"))yes++;else no++;refresh(p);}else alert(p,"Bereits abgestimmt");}
   case "react31","typing31","read31","reply31"->{
    var q=Bukkit.getPlayerExact(arg);if(q==null||!b.linked(q)||!p.canSee(q)||!q.canSee(p)||!b.db.containsKey("friend."+u+"."+q.getUniqueId())||!p.hasPermission("unitedlizard.mail")||!q.hasPermission("unitedlizard.mail"))return true;
    long now=System.currentTimeMillis();if(now-cooldown.getOrDefault(u,0L)<1200)return true;cooldown.put(u,now);
    b.send(q,"social31 "+cmd+" "+p.getName()+" "+(a.length==3?clean(a[2],120):""));
   }
   case "ping31"->{
    if(!allowed(p,"pings")||a.length!=3||!arg.matches("[0-7]"))return true;String[] xyz=a[2].split(" ",4);if(xyz.length<3)return true;
    Location point=new Location(p.getWorld(),Integer.parseInt(xyz[0]),Integer.parseInt(xyz[1]),Integer.parseInt(xyz[2]));
    if(point.distanceSquared(p.getLocation())>16384)return true;
    for(Player q:Bukkit.getOnlinePlayers())if(q!=p&&q.getWorld()==p.getWorld()&&q.canSee(p)&&b.same(u,q.getUniqueId())&&allowed(q,"pings"))b.send(q,"ping31 "+p.getName()+" "+arg+" "+clean(a[2],100));
   }
   case "ack31"->{var q=Bukkit.getPlayerExact(arg);if(q!=null&&q.canSee(p)&&b.same(u,q.getUniqueId()))alert(q,p.getName()+" bestätigt deinen Ping");}
   case "invite31","accept31","play31","stop31"->{
    if(!allowed(p,"games"))return true;
    if(cmd.equals("stop31")){Match m=games.get(u);if(m!=null){var q=Bukkit.getPlayer(m.x.equals(u)?m.o:m.x);if(q!=null)b.send(q,"game31 ......... Abgebrochen");end(u);}return true;}
    if(cmd.equals("play31")){var m=games.get(u);if(m!=null){String result=m.play(u,Integer.parseInt(arg));if(result!=null){for(UUID id:List.of(m.x,m.o)){Player q=Bukkit.getPlayer(id);if(q!=null)b.send(q,"game31 "+m.board+" "+result);}if(!result.endsWith("dran")){if(result.endsWith("gewinnt")){b.plus.add(p,"games32",1);b.save();}end(u);}}}return true;}
    Player q=Bukkit.getPlayerExact(arg);if(q==null||q==p||!b.linked(q)||!q.canSee(p)||!p.canSee(q)||!b.db.containsKey("friend."+u+"."+q.getUniqueId())||!allowed(q,"games"))return true;
    UUID v=q.getUniqueId();if(games.containsKey(v)||games.containsKey(u))return true;
    if(cmd.equals("invite31")){requests.put(v,u);b.send(q,"match31 "+p.getName());}
    else if(requests.remove(u,v)){var m=new Match(v,u);games.put(v,m);games.put(u,m);b.send(q,"game31 ......... Du bist X · X beginnt");b.send(p,"game31 ......... Du bist O · X beginnt");}
   }
   default->{return false;}
  }return true;
 }
}
