package de.unitedlizard;
import java.util.*;
import java.time.*;
import org.bukkit.*;
import org.bukkit.entity.Player;
import org.bukkit.event.*;
import org.bukkit.event.block.*;
import org.bukkit.event.entity.*;
import org.bukkit.event.player.*;
class Plus implements Listener {
 final BridgePlugin b;
 Plus(BridgePlugin plugin){b=plugin;}
 final Map<UUID,UUID> versus=new HashMap<>();
 final Map<UUID,Long> until=new HashMap<>(),last=new HashMap<>();
 final Map<UUID,Integer> combo=new HashMap<>();
 final Map<UUID,String> status=new HashMap<>();
 final Map<UUID,Location> previous=new HashMap<>();
 int ticks;
 long value(String key){return Long.parseLong(b.db.getProperty(key,"0"));}
 void add(Player p,String field,long amount){
  if(!b.linked(p))return;
  String key="score."+p.getUniqueId()+"."+field;
  b.db.setProperty(key,""+(value(key)+amount));
 }
 long xp(UUID u){
  String k="score."+u+".";
  return value(k+"active")/1800*50+value(k+"placed")/1000*100+value(k+"wins")*25+value(k+"projects")*500+value(k+"bonus");
 }
 void reward(Player p,long day){
  var u=p.getUniqueId();String k="score."+u+".";
  long active=value(k+"active"),blocks=value(k+"placed");
  long week=Math.floorDiv(day+3,7);
  for(int j=0;j<2;j++){
   String prefix=k+(j==0?"daily":"weekly");long period=j==0?day:week;
   if(!(""+period).equals(b.db.getProperty(prefix))){
    b.db.setProperty(prefix,""+period);b.db.setProperty(prefix+"start",""+(j==0?active:blocks));b.db.remove(prefix+"won");
   }
   long progress=(j==0?active:blocks)-value(prefix+"start");
   if(progress>=(j==0?1800:3500)&&!b.db.containsKey(prefix+"won")){
    b.db.setProperty(prefix+"won","1");add(p,"bonus",j==0?150:750);b.msg(p,j==0?"Tagesziel · +150 XP":"Wochenziel · +750 XP");
   }
  }
  long level=xp(u)/500+1;
  if(level>value(k+"level")){b.db.setProperty(k+"level",""+level);if(level>1)b.send(p,"activity level "+level);}
 }
 void dashboard(Player p){
  var u=p.getUniqueId();String k="score."+u+".";
  reward(p,LocalDate.now().toEpochDay());
  long xp=xp(u);
  b.send(p,"level "+xp+" "+(value(k+"active")-value(k+"dailystart"))+" "+(value(k+"placed")-value(k+"weeklystart"))+" "+value(k+"seconds")+" "+value(k+"placed")+" "+value(k+"wins")+" "+value(k+"projects")+" "+Math.round(Bukkit.getTPS()[0]*10));
 }
 void pulse(){
  ticks++;
  for(var p:Bukkit.getOnlinePlayers())if(b.linked(p)){
   var u=p.getUniqueId();add(p,"seconds",1);
   reward(p,LocalDate.now().toEpochDay());
   if(p.getIdleDuration().toSeconds()<300)add(p,"active",1);
   if(ticks%30==0)dashboard(p);
   if(ticks%60==0){
    b.db.setProperty("lastseen."+u,""+System.currentTimeMillis());
    for(var q:Bukkit.getOnlinePlayers())if(q!=p&&b.linked(q)&&b.db.containsKey("friend."+u+"."+q.getUniqueId())&&p.canSee(q)&&q.canSee(p)&&!"Unsichtbar".equals(status.get(q.getUniqueId()))&&!"Unsichtbar".equals(status.get(u)))add(p,"shared."+q.getUniqueId(),60);
   }
   String base="score."+u+".day"+LocalDate.now().toEpochDay();b.db.setProperty(base,""+(value(base)+1));
   var l=p.getLocation();var old=previous.put(u,l);
   if(old!=null&&old.getWorld()==l.getWorld()&&old.distance(l)<30&&!p.isInsideVehicle()&&!p.isFlying()&&!p.isGliding())add(p,"cm",Math.round(old.distance(l)*100));
   if(ticks%30==0){b.db.remove("score."+u+".day"+(LocalDate.now().toEpochDay()-30));medals(p);}
  }
  if(ticks%30==0&&!b.members.isEmpty())b.save();
 }
 @EventHandler public void teleport(PlayerTeleportEvent e){previous.remove(e.getPlayer().getUniqueId());}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void place(BlockPlaceEvent e){if(e.canBuild())add(e.getPlayer(),"placed",1);}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void dig(BlockBreakEvent e){add(e.getPlayer(),"broken",1);}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void swing(PlayerAnimationEvent e){if(e.getAnimationType()==PlayerAnimationType.ARM_SWING)add(e.getPlayer(),"swings",1);}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void hurt(EntityDamageEvent e){
  if(e.getEntity() instanceof Player p&&e.getFinalDamage()>0){add(p,"taken",Math.round(10*e.getFinalDamage()));if(p.hasPermission("unitedlizard.combat"))b.send(p,"injury "+e.getCause().name()+" "+Math.round(10*e.getFinalDamage()));combo.remove(p.getUniqueId());}
 }
 void hit(Player p,EntityDamageByEntityEvent e){
  var victim=e.getEntity();if(victim.getWorld()!=p.getWorld())return;
  var u=p.getUniqueId();long now=System.currentTimeMillis();int n=now-last.getOrDefault(u,0L)<2100?combo.getOrDefault(u,0)+1:1;
  combo.put(u,n);last.put(u,now);String k="score."+u+".best";if(n>value(k))b.db.setProperty(k,""+n);
  add(p,"hits",1);add(p,"damage",Math.round(10*e.getFinalDamage()));
  var eye=p.getEyeLocation().toVector();var box=victim.getBoundingBox();
  var point=eye.clone();point.setX(Math.clamp(eye.getX(),box.getMinX(),box.getMaxX()));point.setY(Math.clamp(eye.getY(),box.getMinY(),box.getMaxY()));point.setZ(Math.clamp(eye.getZ(),box.getMinZ(),box.getMaxZ()));
  b.send(p,"strike "+Math.round(point.distance(eye)*100)+" "+Math.round(10*e.getFinalDamage())+" "+victim.getEntityId());
 }
 void start(Player p,Player q){UUID u=p.getUniqueId(),v=q.getUniqueId();end(u);end(v);versus.put(u,v);versus.put(v,u);until.put(u,System.currentTimeMillis()+300000);until.put(v,until.get(u));}
 void end(UUID u){var v=versus.remove(u);until.remove(u);if(v!=null){versus.remove(v);until.remove(v);}}
 void leave(UUID u){end(u);last.remove(u);combo.remove(u);previous.remove(u);status.remove(u);}
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true) public void death(PlayerDeathEvent e){
  var p=e.getEntity();var u=p.getUniqueId();var q=p.getKiller();add(p,"deaths",1);
  if(q!=null&&q!=p&&b.linked(p)){add(q,"kills",1);b.send(q,"activity kill");
   if(q.getUniqueId().equals(versus.get(u))&&until.get(u)>System.currentTimeMillis()){add(q,"wins",1);add(p,"loss",1);b.send(q,"combat31 duel Sieg gegen "+p.getName());b.send(p,"combat31 duel Niederlage gegen "+q.getName());b.msg(q,"Duell gewonnen");b.msg(p,"Duell verloren");}}
  end(u);
 }
 static final String[] fields="placed broken cm seconds wins loss kills deaths hits swings damage taken best projects".split(" ");
 static final int[] goals={1000,100000,1000000,10,100,10000000,360000,10},indices={0,0,0,4,4,2,3,13};
 void medals(Player p){
  String key="score."+p.getUniqueId()+".";int mask=0;
  for(int i=0;i<8;i++)if(value(key+fields[indices[i]])>=goals[i])mask|=1<<i;
  if(mask!=value(key+"mask")){b.db.setProperty(key+"mask",""+mask);b.send(p,"trophy "+mask);}
 }
 void log(String k,String entry,int max){String[] a=b.db.getProperty(k,"").split("\\|");b.db.setProperty(k,entry.replace('|','/')+"|"+String.join("|",Arrays.copyOf(a,Math.min(max-1,a.length))));}
 void audit(Player p,String entry){log("audit",LocalDate.now()+" "+p.getName()+" "+entry,30);}
 void history(UUID u,UUID v,String line){log("chat."+u,line,20);log("chat."+v,line,20);}
 void list(Player p,String k,String t){String v=b.db.getProperty(k,"");b.send(p,t+" "+v.substring(0,Math.min(v.length(),1800)));}
 boolean special(Player p,String input){
  var u=p.getUniqueId();
  if(input.startsWith("buddy ")){
   String name=input.substring(6);String prefix="friend."+u+".";
   for(String k:b.db.stringPropertyNames())if(k.startsWith(prefix)&&name.equalsIgnoreCase(b.db.getProperty(k))){
    UUID v=UUID.fromString(k.substring(prefix.length()));var q=Bukkit.getPlayer(v);
    if(b.db.containsKey("private."+v)||"Unsichtbar".equals(status.get(v))||q!=null&&!p.canSee(q)){b.send(p,"buddy Privat");return true;}
    long stamp=value("lastseen."+v);
    b.send(p,"buddy "+name+" · "+(q!=null?"Online":stamp==0?"Unbekannt":"vor "+Math.max(0,(System.currentTimeMillis()-stamp)/60000)+" min")+" · gemeinsam "+value("score."+u+".shared."+v)/60+" min");return true;}
   b.send(p,"buddy Nur für Freunde");return true;
  }
  if(input.equals("privacy")){if(b.db.remove("private."+u)==null)b.db.setProperty("private."+u,"1");b.msg(p,"Aktivitätsdaten "+(b.db.containsKey("private."+u)?"privat":"für Freunde sichtbar"));return true;}
  if(input.startsWith("market ")){
   String price=b.expansion(p,b.db.getProperty("price.placeholder","%unitedlizard_hand_price%"),"Nicht eingerichtet");
   b.send(p,"price "+price);return true;
  }
  if(input.startsWith("pet ")){
   int n=Integer.parseInt(input.substring(4));if(n<0||n>262143)return true;
   if(((n>>6)&7)>=4&&(value("score."+u+".mask")&(1L<<((n>>9)&7)))==0)n&=~(7<<6);
   for(var q:Bukkit.getOnlinePlayers())if(p!=q&&b.linked(q)&&q.canSee(p)&&q.getWorld()==p.getWorld()&&q.getLocation().distanceSquared(p.getLocation())<4096)b.send(q,"pet "+u+" "+n);
   return true;
  }
  if(input.startsWith("observe ")){
   if(!b.staff(p)||p.getGameMode()!=GameMode.SPECTATOR){b.msg(p,"Teamrecht und Zuschauermodus erforderlich");return true;}
   var q=Bukkit.getPlayerExact(input.substring(8));if(q!=null&&q!=p&&p.canSee(q)&&q.getWorld()==p.getWorld()){p.setSpectatorTarget(q);audit(p,"Beobachtet "+q.getName());}else b.msg(p,"Spieler in dieser Welt nicht gefunden");return true;
  }
  if(input.equals("site")){
   String[] data=b.db.getProperty("site."+u,"").split(" ");
   if(data.length==4&&b.db.containsKey("task."+u)&&data[0].equals(p.getWorld().getUID().toString()))b.send(p,"track "+data[1]+" "+data[2]+" "+data[3]);else b.msg(p,"Kein Projekt in dieser Welt");return true;
  }
  if(input.equals("bounds")){
   String bounds=b.expansion(p,b.db.getProperty("bounds.placeholder","%unitedlizard_plot_bounds%"),"").trim();
   if(bounds.matches("-?[0-9]{1,8}( -?[0-9]{1,8}){5}"))b.send(p,"track "+bounds);else b.msg(p,"Plot-Grenzen nicht verfügbar");return true;
  }
  return false;
 }
 boolean route(Player p,String input){
  var u=p.getUniqueId();String key="score."+u+".";String[] a=input.split(" ",2);String arg=a.length==2?a[1].trim():"";
  switch(a[0]){
   case "dashboard"->dashboard(p);
   case "decline"->{if(arg.equals("duel"))b.duels.remove(u);if(arg.equals("invite"))b.invites.remove(u);if(arg.startsWith("friend ")){var q=Bukkit.getPlayerExact(arg.substring(7));if(q!=null)b.db.remove("request."+u+"."+q.getUniqueId());}b.msg(p,"Anfrage abgelehnt");}
   case "career"->{
    medals(p);var out=new StringJoiner(" ");for(String f:fields)out.add(""+value(key+f));out.add(""+value(key+"mask"));
    for(int i=0;i<30;i++)out.add(""+value(key+"day"+(LocalDate.now().toEpochDay()-i)));
    b.send(p,"career "+out);
    var top=new StringJoiner("|");Bukkit.getOnlinePlayers().stream().filter(q->b.linked(q)&&p.canSee(q)&&!"Unsichtbar".equals(status.get(q.getUniqueId()))).sorted(Comparator.comparingLong((Player q)->value("score."+q.getUniqueId()+".wins")).reversed()).limit(12).forEach(q->top.add(q.getName()+" · "+value("score."+q.getUniqueId()+".wins")+" Siege"));b.send(p,"ranking "+top);
   }
   case "presence"->{if(Set.of("Online","Beschäftigt","AFK","Unsichtbar").contains(arg))status.put(u,arg);}
   case "circle"->{
    if(p.hasPermission("unitedlizard.mail")){list(p,"chat."+u,"friendslog");b.send(p,"myinbox "+b.db.stringPropertyNames().stream().filter(k->k.startsWith("mail."+u+".")).count());}
    var l=new StringJoiner("|");for(var q:Bukkit.getOnlinePlayers())if(p.canSee(q)&&b.db.containsKey("friend."+u+"."+q.getUniqueId())){
     String st=status.getOrDefault(q.getUniqueId(),"Online");if(!st.equals("Unsichtbar"))l.add(q.getName()+" · "+st);}
    b.send(p,"roster "+l.toString().substring(0,Math.min(l.length(),1700)));
    var owner=b.parties.getOrDefault(u,u);b.send(p,"groupinfo "+b.db.getProperty("group."+owner,"Gruppe")+" · "+(owner.equals(u)?"Leitung":b.db.containsKey("mod."+owner+"."+u)?"Moderator":"Mitglied"));
   }
   case "groupname"->{if(!b.parties.containsKey(u)&&arg.length()<=30)b.db.setProperty("group."+u,arg);}
   case "promote","voice"->{
    var q=Bukkit.getPlayerExact(arg);if(!b.linked(q)||!p.canSee(q)||!b.same(u,q.getUniqueId()))return true;
    if(a[0].equals("promote")&&!b.parties.containsKey(u)&&q!=p){String k="mod."+u+"."+q.getUniqueId();if(b.db.remove(k)==null)b.db.setProperty(k,"1");b.msg(p,"Rolle geändert");}
    if(a[0].equals("voice")&&(!b.parties.containsKey(u)||b.db.containsKey("mod."+b.parties.get(u)+"."+u)))b.send(q,"activity voice "+p.getName());
   }
   case "journal","claim","memo","signoff","warn","priority"->{
    if(!b.staff(p)){b.msg(p,"Teamrecht erforderlich");return true;}
    if(a[0].equals("memo")&&arg.isEmpty())return true;
    if(a[0].equals("claim")&&b.db.containsKey("report")){if(b.db.containsKey("claim")){b.msg(p,"Bereits übernommen");return true;}b.db.setProperty("claim",p.getName());}
    if(a[0].equals("priority")&&Set.of("Normal","Hoch","Dringend").contains(arg))b.db.setProperty("priority",arg);
    if(a[0].equals("signoff")){var q=Bukkit.getPlayerExact(arg);if(!b.linked(q)||!b.db.containsKey("task."+q.getUniqueId())||!"100".equals(b.db.getProperty("progress."+q.getUniqueId()))){b.msg(p,"Online und 100 % erforderlich");return true;}b.db.remove("task."+q.getUniqueId());add(q,"projects",1);b.send(q,"task Abgenommen");}
    if(a[0].equals("warn")){var t=arg.split(" ",2);var q=Bukkit.getPlayerExact(t[0]);if(t.length<2||!b.linked(q))return true;b.msg(q,"Verwarnung · "+t[1]);}
    if(!a[0].equals("journal")){audit(p,a[0]+" "+arg);b.save();}
    list(p,"audit","stafflog");b.send(p,"reportinfo "+b.db.getProperty("priority","Normal")+" · "+b.db.getProperty("claim","Offen")+" · "+b.db.getProperty("report","Keine Meldungen"));
    var t=new StringJoiner("|");for(var q:Bukkit.getOnlinePlayers()){String k=""+q.getUniqueId();if(p.canSee(q)&&b.db.containsKey("task."+k))t.add(q.getName()+" "+b.db.getProperty("progress."+k,"0")+"% "+b.db.getProperty("task."+k)+" · "+b.db.getProperty("mat."+k,"–"));}b.send(p,"projectlog "+t.toString().substring(0,Math.min(1800,t.length())));
   }
   default->{return false;}
  }return true;
 }
}
