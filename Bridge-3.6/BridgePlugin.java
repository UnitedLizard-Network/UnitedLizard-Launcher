package de.unitedlizard;
import org.bukkit.*;
import org.bukkit.entity.Player;
import org.bukkit.event.*;
import org.bukkit.event.player.PlayerQuitEvent;
import org.bukkit.plugin.java.JavaPlugin;
import org.bukkit.plugin.messaging.PluginMessageListener;
import java.util.*;
import java.util.concurrent.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.io.*;
public final class BridgePlugin extends JavaPlugin implements PluginMessageListener,Listener {
 public static final String CHANNEL="unitedlizard:bridge_v1";
 private final CosmeticSync cosmetics=new CosmeticSync(this);
 private final Hub11 hub=new Hub11(this);
 private final Network31 network=new Network31(this);
 public UnitedAPI api(){return network;}
 final Plus plus=new Plus(this);
 final Map<UUID,Long> reports=new HashMap<>();
 final Set<UUID> members=new HashSet<>();
 final Map<UUID,Long> last=new HashMap<>();
 final Map<UUID,UUID> invites=new HashMap<>(),parties=new HashMap<>();
 final Map<UUID,UUID> duels=new HashMap<>();
 final Map<UUID,Long> cooldown=new HashMap<>();
 final Properties db=new Properties();
 final ExecutorService storage=Executors.newSingleThreadExecutor();
 Path file;
 @Override public void onEnable(){
  file=getDataFolder().toPath().resolve("data.properties");
  try{Files.createDirectories(file.getParent());if(Files.exists(file))try(var in=Files.newInputStream(file)){db.load(in);}}catch(Exception e){throw new IllegalStateException(e);}
  Bukkit.getMessenger().registerIncomingPluginChannel(this,CHANNEL,this);
  Bukkit.getMessenger().registerOutgoingPluginChannel(this,CHANNEL);
  hub.start();
  Bukkit.getScheduler().runTaskTimer(this,cosmetics::tick,10,10);
  Bukkit.getPluginManager().registerEvents(this,this);
  Bukkit.getPluginManager().registerEvents(network,this);network.start();
  Bukkit.getPluginManager().registerEvents(plus,this); Bukkit.getScheduler().runTaskTimer(this,plus::pulse,20,20);
 }
 @Override public void onDisable(){
  save();storage.shutdown();try{storage.awaitTermination(10,TimeUnit.SECONDS);}catch(InterruptedException e){Thread.currentThread().interrupt();}
 }
 @EventHandler(priority=EventPriority.MONITOR,ignoreCancelled=true)
 public void combat(org.bukkit.event.entity.EntityDamageByEntityEvent e){
  if(e.getFinalDamage()<=0||!(e.getEntity() instanceof org.bukkit.entity.LivingEntity))return;
  Object source=e.getDamager();
  if(source instanceof org.bukkit.entity.Projectile shot)source=shot.getShooter();
  if(source instanceof Player p&&p!=e.getEntity()&&linked(p)&&p.canSee(e.getEntity())&&p.hasPermission("unitedlizard.combat"))plus.hit(p,e);
 }
 @EventHandler public void disconnect(PlayerQuitEvent e){
  cosmetics.quit(e.getPlayer().getUniqueId());
  UUID u=e.getPlayer().getUniqueId();network.leave(u);plus.leave(u);duels.remove(u);duels.values().removeIf(u::equals);cooldown.remove(u);members.remove(u);last.remove(u);invites.remove(u);parties.remove(u);
  parties.values().removeIf(u::equals);invites.values().removeIf(u::equals);
 }
 void save(){
  var snapshot=(Properties)db.clone();
  storage.execute(()->{try{var tmp=file.resolveSibling("data.tmp");try(var out=Files.newOutputStream(tmp)){snapshot.store(out,"UnitedLizard Bridge");}Files.move(tmp,file,StandardCopyOption.REPLACE_EXISTING);}catch(Exception e){getLogger().severe(e.toString());}});
 }
 public void onPluginMessageReceived(String channel,Player p,byte[] bytes){
  if(!CHANNEL.equals(channel)||bytes.length>1004)return;
  try{
   String text=Codec.decode(bytes);
   if(text.length()>250||text.chars().anyMatch(Character::isISOControl))return;
   if(!Bukkit.isPrimaryThread()){Bukkit.getScheduler().runTask(this,()->receive(p,text));return;}receive(p,text);
  }catch(IllegalArgumentException ignored){}
 }
 void receive(Player p,String input){
  if(!p.isOnline()||!p.hasPermission("unitedlizard.use"))return;
  if(input.startsWith("wear36 ")){cosmetics.accept(p.getUniqueId(),input.substring(7));return;}
  long now=System.currentTimeMillis();if(now-last.getOrDefault(p.getUniqueId(),0L)<150)return;
  last.put(p.getUniqueId(),now);members.add(p.getUniqueId());
  try{if(!hub.handle(p,input)&&!network.handle(p,input)&&!plus.special(p,input)&&!plus.route(p,input))handle(p,input);}catch(IllegalArgumentException ignored){}
 }
 String expansion(Player p,String token,String fallback){
  try{
   if(!Bukkit.getPluginManager().isPluginEnabled("PlaceholderAPI"))return fallback;
   Object value=Class.forName("me.clip.placeholderapi.PlaceholderAPI").getMethod("setPlaceholders",org.bukkit.OfflinePlayer.class,String.class).invoke(null,p,token);
   if(value instanceof String v&&!v.isBlank()&&!v.contains("%")&&v.length()<=80&&v.chars().noneMatch(Character::isISOControl))return v;
  }catch(ReflectiveOperationException|LinkageError|RuntimeException ignored){}
  return fallback;
 }
 boolean linked(Player p){return p!=null&&members.contains(p.getUniqueId())&&p.hasPermission("unitedlizard.use");}
 void send(Player p,String message){if(linked(p))p.sendPluginMessage(this,CHANNEL,Codec.encode(message));}
 void msg(Player p,String message){send(p,"msg "+message);}
 boolean same(UUID a,UUID b){return parties.getOrDefault(a,a).equals(parties.getOrDefault(b,b));}
 boolean staff(Player p){return p.hasPermission("unitedlizard.staff");}
 void handle(Player p,String input){
  var all=Bukkit.getOnlinePlayers();var u=p.getUniqueId();boolean op=staff(p);
  String[] a=input.split(" ",2);String arg=a.length==2?a[1].trim():"";
  switch(a[0]){
   case "dm"->{
    String[] t=arg.split(" ",2);
    if(t.length<2||t[1].isBlank()||arg.length()>120||!p.hasPermission("unitedlizard.mail"))return;
    UUID v=null;String prefix="friend."+u+".";
    for(String k:db.stringPropertyNames())if(k.startsWith(prefix)&&db.getProperty(k).equalsIgnoreCase(t[0])){v=UUID.fromString(k.substring(prefix.length()));break;}
    if(v==null||!db.containsKey("friend."+v+"."+u)){msg(p,"Nur für bestätigte Freunde");return;}
    String box="mail."+v+".";
    if(db.stringPropertyNames().stream().filter(k->k.startsWith(box)).limit(40).count()>=40){msg(p,"Postfach voll");return;}
    long time=System.currentTimeMillis();if(time-cooldown.getOrDefault(u,0L)<2500){msg(p,"Bitte kurz warten");return;}
    cooldown.put(u,time);db.setProperty(box+time+"."+u,p.getName()+": "+t[1]);plus.history(u,v,p.getName()+">"+t[0]+" "+t[1]);save();msg(p,"Nachricht hinterlegt");
    var q=Bukkit.getPlayer(v);if(linked(q))msg(q,"Neue Nachricht im Postfach");
   }
   case "mail","read"->{
    if(!p.hasPermission("unitedlizard.mail"))return;
    String box="mail."+u+".";
    if(a[0].equals("read")&&arg.matches("[0-9]+[.][0-9a-f-]{36}")&&db.remove(box+arg)!=null)save();
    String key=db.stringPropertyNames().stream().filter(k->k.startsWith(box)).sorted().findFirst().orElse("");
    send(p,"mailid "+(key.isEmpty()?"":key.substring(box.length())));
    send(p,"mail "+db.getProperty(key,"Keine Nachrichten"));
   }
   case "duel","acceptduel"->{
    var q=Bukkit.getPlayerExact(arg);
    if(q==null||p==q||!linked(q)||!p.canSee(q)||!q.canSee(p)||!db.containsKey("friend."+u+"."+q.getUniqueId())){msg(p,"Nur für Freunde online");return;}
    if(a[0].equals("duel")){
     long time=System.currentTimeMillis();if(time-cooldown.getOrDefault(u,0L)<5000){msg(p,"Bitte kurz warten");return;}
     cooldown.put(u,time);duels.put(q.getUniqueId(),u);send(q,"duel "+p.getName());msg(p,"Anfrage gesendet");
    }else if(duels.remove(u,q.getUniqueId())){plus.start(p,q);msg(p,"Duell mit "+q.getName()+" vereinbart");msg(q,p.getName()+" nimmt das Duell an");send(p,"duel ");}
   }
   case "info" -> {
    StringBuilder friends=new StringBuilder(),team=new StringBuilder(),users=new StringBuilder();
    for(var q:all)if(p.canSee(q)){
     if(db.containsKey("friend."+u+"."+q.getUniqueId()))friends.append(q.getName()).append(",");
     if(same(u,q.getUniqueId()))team.append(q.getName()).append(",");
     if(linked(q))users.append(q.getName()).append(",");
     if(db.containsKey("request."+u+"."+q.getUniqueId()))send(p,"request "+q.getName());
    }
    send(p,"info "+(op?"Team":"Spieler")+" · "+all.size()+" online · "+Math.min(20,Math.round(Bukkit.getTPS()[0]))+" TPS");
    friends.setLength(0);
    for(String k:db.stringPropertyNames())if(k.startsWith("friend."+u+"."))friends.append(db.getProperty(k)).append(",");
    send(p,"friends "+friends.substring(0,Math.min(1800,friends.length())));
    send(p,"progress "+db.getProperty("progress."+u,"0"));
    send(p,"mat "+db.getProperty("mat."+u,"–"));
    StringBuilder staffOnline=new StringBuilder();if(op)for(Player q:all)if(staff(q)&&p.canSee(q))staffOnline.append(q.getName()).append(" ");
    if(op)send(p,"staff "+staffOnline.substring(0,Math.min(1800,staffOnline.length())));
    send(p,"rank "+expansion(p,"%luckperms_primary_group_name%",Optional.ofNullable(p.getScoreboard().getEntryTeam(p.getName())).map(t->t.getName()).orElse(op?"Team":"Spieler")));
    String plot=expansion(p,"%plotsquared_currentplot_xy%","");
    send(p,"plot "+(plot.isEmpty()?"":plot+" · "+expansion(p,"%plotsquared_currentplot_owner%","–")));
    StringBuilder idle=new StringBuilder();for(Player q:all)if(p.canSee(q)&&q.getIdleDuration().toSeconds()>=300)idle.append(q.getName()).append(",");
    send(p,"afk "+idle.substring(0,Math.min(1800,idle.length())));
    send(p,"party "+team.substring(0,Math.min(1800,team.length())));
    send(p,"users "+users.substring(0,Math.min(1800,users.length())));
    send(p,"task "+db.getProperty("task."+u,"Keine Aufgabe"));
    send(p,"event "+db.getProperty("event","Kein Event"));
    if(op)send(p,"report "+db.getProperty("report","Keine Meldungen"));
    send(p,"stats "+p.getStatistic(Statistic.PLAY_ONE_MINUTE)/1200+" min · "+p.getStatistic(Statistic.PLAYER_KILLS)+" Kills · "+p.getStatistic(Statistic.DEATHS)+" Tode");
   }
   case "friend","invite","remove" ->{
    var q=Bukkit.getPlayerExact(arg);
    if(q==null||q==p||!linked(q)||!p.canSee(q)){msg(p,"Spieler nicht verfügbar");return;}
    UUID v=q.getUniqueId();
    if(a[0].equals("remove")){db.remove("friend."+u+"."+v);db.remove("friend."+v+"."+u);save();msg(p,"Freund entfernt");return;}
    if(a[0].equals("invite")){
     if(!db.containsKey("friend."+u+"."+v)){msg(p,"Nur für Freunde");return;}
     invites.put(v,u);send(q,"invite "+p.getName());msg(p,"Gruppeneinladung verschickt");return;
    }
    if(db.containsKey("friend."+u+"."+v)){msg(p,"Bereits befreundet");return;}
    if(db.containsKey("request."+u+"."+v)){
     db.remove("request."+u+"."+v);db.setProperty("friend."+u+"."+v,q.getName());db.setProperty("friend."+v+"."+u,p.getName());send(p,"friend "+q.getName());send(q,"friend "+p.getName());
    }else{db.setProperty("request."+v+"."+u,p.getName());send(q,"request "+p.getName());msg(p,"Anfrage verschickt");}save();
   }
   case "join"->{var v=invites.remove(u);if(v!=null&&Bukkit.getPlayer(v)!=null&&db.containsKey("friend."+u+"."+v)){parties.put(u,parties.getOrDefault(v,v));msg(p,"Gruppe beigetreten");}else msg(p,"Keine Einladung");}
   case "leave"->{parties.remove(u);parties.values().removeIf(u::equals);msg(p,"Gruppe verlassen");}
   case "team"->{if(!arg.isBlank())for(var q:all)if(same(u,q.getUniqueId()))msg(q,"[Team] "+p.getName()+": "+arg);}
   case "mark"->{
    String[] b=arg.split(" ");if(b.length!=4)return;
    int k=Integer.parseInt(b[0]);var pos=new Location(p.getWorld(),Integer.parseInt(b[1]),Integer.parseInt(b[2]),Integer.parseInt(b[3]));
    if(k<0||k>6||pos.distanceSquared(p.getLocation())>16384)return;
    for(var q:all)if(q!=p&&same(u,q.getUniqueId())&&q.getWorld()==p.getWorld())send(q,"mark "+p.getName()+" "+arg);
   }
   case "look","emote"->{
    int n=Integer.parseInt(arg);if(n<0||n>11)return;
    if(a[0].equals("look")&&n==7&&!p.hasPermission("unitedlizard.builder"))return;
    for(var q:all)if(q!=p&&q.canSee(p)&&p.getWorld()==q.getWorld()&&p.getLocation().distanceSquared(q.getLocation())<4096)send(q,a[0]+" "+u+" "+n);
   }
   case "progress","mat"->{
    if(!db.containsKey("task."+u)){msg(p,"Keine aktive Aufgabe");return;}
    if(a[0].equals("progress"))arg=""+Math.clamp(Integer.parseInt(arg),0,100);
    db.setProperty(a[0]+"."+u,arg);send(p,a[0]+" "+arg);save();
   }
   case "project"->{
    if(!db.containsKey("task."+u)||!p.hasPermission("unitedlizard.projectteleport")){msg(p,"Kein Projekt oder fehlendes Recht");return;}
    var coords=db.getProperty("site."+u,"").split(" ");
    if(coords.length!=4)return;
    var world=Bukkit.getWorld(UUID.fromString(coords[0]));if(world==null)return;
    var target=new Location(world,Integer.parseInt(coords[1])+.5,Integer.parseInt(coords[2]),Integer.parseInt(coords[3])+.5);
    if(!world.getWorldBorder().isInside(target)||!target.getBlock().isEmpty()||!target.clone().add(0,1,0).getBlock().isEmpty()||!target.clone().subtract(0,1,0).getBlock().getType().isSolid()){msg(p,"Projektziel blockiert");return;}
    p.teleport(target,org.bukkit.event.player.PlayerTeleportEvent.TeleportCause.PLUGIN);
   }
   case "report"->{if(arg.isBlank())return;
    if(System.currentTimeMillis()-reports.getOrDefault(u,0L)<30000){msg(p,"Bitte 30 Sekunden warten");return;}reports.put(u,System.currentTimeMillis());String data=p.getName()+": "+arg;if(!db.containsKey("report"))db.setProperty("report",data);else db.setProperty("queue."+System.currentTimeMillis()+"."+u,data);save();for(var q:all)if(staff(q))send(q,"report "+db.getProperty("report"));msg(p,"Meldung übermittelt");}
   case "done"->{if(db.containsKey("task."+u)){db.remove("task."+u);save();send(p,"task Erledigt");}}
   case "assign","event","resolve"->{
    if(!op){msg(p,"Teamrecht erforderlich");return;}
    if(a[0].equals("event")){db.setProperty("event",arg);for(var q:all)send(q,"event "+arg);}
    else if(a[0].equals("resolve")){db.remove("claim");db.remove("priority");plus.audit(p,"Erledigt "+db.getProperty("report",""));db.remove("report");db.stringPropertyNames().stream().filter(k->k.startsWith("queue.")).sorted().findFirst().ifPresent(k->db.setProperty("report",(String)db.remove(k)));send(p,"report "+db.getProperty("report","Erledigt"));}
    else{var b=arg.split(" ",2);var q=Bukkit.getPlayerExact(b[0]);if(q==null||b.length!=2){msg(p,"Name und Aufgabe angeben");return;}var loc=p.getLocation();
     plus.audit(p,"Auftrag "+arg);db.setProperty("site."+q.getUniqueId(),p.getWorld().getUID()+" "+loc.getBlockX()+" "+loc.getBlockY()+" "+loc.getBlockZ());
     db.remove("mat."+q.getUniqueId());db.remove("progress."+q.getUniqueId());db.setProperty("task."+q.getUniqueId(),b[1]);send(q,"task "+b[1]);}
    save();msg(p,"Gespeichert");
   }
  }
 }
}
