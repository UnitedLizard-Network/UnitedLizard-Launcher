import java.awt.*;
import java.awt.image.*;
import java.awt.event.*;
import java.io.*;
import java.nio.file.*;
import java.nio.channels.*;
import java.net.URI;
import java.util.*;
import javax.imageio.ImageIO;
import javax.swing.*;
import javax.swing.border.*;
import com.formdev.flatlaf.FlatDarkLaf;
import static java.nio.file.Files.*;

public class Launcher {
 static final Color BG=c(0x09071b),SIDE=c(0x100d24),CARD=c(0x17132e),TEXT=c(0xf7f7f8),MUTE=c(0xb6b0d2),VIOLET=c(0x7755ff),BTN=c(0x272143);
 static Color c(int v){return new Color(v);}
 static final String[] pages={"Übersicht","Profile","Mods","Konsole","Einstellungen","Konto"};
 static final String[] images={"house","layers","puzzle","terminal","settings-2","user-round"};
 static final Path prefs=Engine.root.resolve("launcher.properties");
 static final Path activate=Engine.root.resolve(".activate");
 static void stage(String message){System.err.println(java.time.Instant.now()+" "+message);Engine.report(message);}
 void reveal(){
  frame.setExtendedState(Frame.NORMAL);
  frame.setLocationRelativeTo(null);
  frame.setVisible(true);
  frame.toFront();
  frame.requestFocus();
 }
 void listenForActivation(){
  Thread.startVirtualThread(()->{
   while(true){
    try{
     if(deleteIfExists(activate))SwingUtilities.invokeLater(()->{reveal();stage("Fenster erneut angefordert");});
     Thread.sleep(500);
    }catch(InterruptedException ex){return;}
    catch(IOException ex){stage("Fensteraktivierung fehlgeschlagen");return;}
   }
  });
 }
 static FileChannel channel;static FileLock lock;
 BufferedImage hero,logo;JFrame frame;JPanel main=panel(BG,0),body;JProgressBar progress;JLabel msg;JTextArea log=new JTextArea();
 Properties conf=new Properties();int page;volatile boolean busy;volatile Process child;Job next;String task="",code="",uri="";int pct;
 Engine e;
 interface Job{void run()throws Exception;}
 static Font font(int n,boolean bold){return new Font("SansSerif",bold?Font.BOLD:Font.PLAIN,n);}
 static JLabel text(String t,int size,Color color,boolean bold){var l=new JLabel(t);l.setFont(font(size,bold));l.setForeground(color);return l;}
 static JLabel title(String s){return text(s,18,TEXT,true);}
 static JLabel small(String s){return text(s,14,MUTE,false);}
 static EmptyBorder pad(int y,int x){return new EmptyBorder(y,x,y,x);}
 static JPanel panel(Color color,int gap){var p=new JPanel(new BorderLayout(gap,gap));p.setBackground(color);p.setOpaque(color!=null);return p;}
 static JPanel row(Component... parts){var p=panel(null,0);p.setLayout(new FlowLayout(FlowLayout.LEFT,6,0));for(var a:parts)p.add(a);return p;}
 static JPanel lines(Component... parts){var p=panel(null,0);p.setLayout(new GridLayout(0,1,0,4));for(var a:parts)p.add(a);return p;}
 static ImageIcon icon(String name){return new ImageIcon(new ImageIcon(Launcher.class.getResource("/icons/"+name+".png")).getImage().getScaledInstance(19,19,Image.SCALE_SMOOTH));}
 static JPanel card(Color color,int gap){
  JPanel p=new JPanel(new BorderLayout(gap,gap)){
   protected void paintComponent(Graphics g){var a=(Graphics2D)g.create();a.setRenderingHint(RenderingHints.KEY_ANTIALIASING,RenderingHints.VALUE_ANTIALIAS_ON);a.setColor(color);a.fillRoundRect(0,0,getWidth(),getHeight(),6,6);a.dispose();}
  };p.setOpaque(false);p.setBorder(pad(16,18));return p;
 }
 void error(Exception x){while(x.getCause() instanceof Exception a&&x instanceof java.util.concurrent.ExecutionException)x=a;
  String m=Objects.toString(x.getMessage(),x.getClass().getSimpleName());log.append("\n"+x.getClass().getSimpleName()+"\n");
  JOptionPane.showMessageDialog(frame,m,"UnitedLizard",JOptionPane.ERROR_MESSAGE);}
 void run(Job j){try{j.run();}catch(Exception x){error(x);}}
 JButton btn(String label,String glyph,boolean primary,Job j){
  var b=new JButton(label);if(glyph!=null)b.setIcon(icon(glyph));b.setIconTextGap(10);b.setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
  b.setBackground(primary?VIOLET:BTN);b.setForeground(TEXT);b.setFont(font(14,true));b.setMargin(new Insets(10,15,10,15));b.addActionListener(a->run(j));return b;
 }
 JButton btn(String label,String glyph,Job j){return btn(label,glyph,false,j);}
 void save()throws Exception{Path t=createTempFile(Engine.root,"prefs","tmp");try(var out=newOutputStream(t)){conf.store(out,null);}Engine.replace(t,prefs);}
 volatile String account="",server="Status abrufen",news="Lokale Ausgabe";
 TrayIcon tray;
 String branch(){return conf.getProperty("channel","Stable");}
 void query(){
  if(GraphicsEnvironment.isHeadless())return;
  server="Status wird geladen …";
  if(page==0)draw();
  Thread.startVirtualThread(()->{
   try{server=Service.status(Service.HOME,25565);}catch(Exception x){server="Status nicht verfügbar";}
   SwingUtilities.invokeLater(()->{if(page==0)draw();});
  });
 }
 void checkUpdates(boolean automatic)throws Exception{
  if(automatic&&!e.allowed("updates"))return;
  showStatus("Updates prüfen");
  try{news=Service.update(e,branch(),true);}
  catch(Exception x){news="Update nicht verfügbar";Engine.report("Updateprüfung "+x.getClass().getName());if(!automatic)throw x;}
 }
 void traySetup(){
  if(!SystemTray.isSupported())return;
  var t=new TrayIcon(logo,"UnitedLizard Launcher");t.setImageAutoSize(true);
  var menu=new PopupMenu();var open=new MenuItem("Launcher öffnen");open.addActionListener(x->reveal());menu.add(open);
  var exit=new MenuItem("Beenden");exit.addActionListener(x->{if(busy)reveal();else System.exit(0);});menu.add(exit);
  t.setPopupMenu(menu);t.addActionListener(x->reveal());t.addMouseListener(new MouseAdapter(){public void mouseClicked(MouseEvent e){if(e.getButton()==1)reveal();}});
  try{SystemTray.getSystemTray().add(t);tray=t;}catch(Exception ex){stage("Infobereich nicht verfügbar");}
 }
 void changes(){
  var text=new JTextArea(Engine.read("Neu.txt")+"\n"+news,18,53);text.setEditable(false);text.setLineWrap(true);text.setWrapStyleWord(true);text.setFont(font(14,false));text.setCaretPosition(0);
  JOptionPane.showMessageDialog(frame,new JScrollPane(text),"Neu in UnitedLizard",JOptionPane.PLAIN_MESSAGE);
 }
 
 void go(int n){page=n;draw();}
 void showStatus(String s){SwingUtilities.invokeLater(()->{task=s;
  int phase=s.startsWith("Profil sichern")?10:s.startsWith("Horizon")?25:s.startsWith("Profil einrichten")?40:s.startsWith("Bei Microsoft")?55:s.startsWith("Minecraft")?70:s.startsWith("Spiel wird")?95:5;
  if(progress!=null){progress.setValue(phase);progress.setIndeterminate(false);}
  log.append(s+"\n");if(msg!=null)msg.setText(s);});}
 void async(Job j){
  if(busy)return;
  busy=true;code="";task="Einrichtung wird geprüft";go(0);
  Thread.startVirtualThread(()->{
   Exception failure=null;
   try{j.run();}catch(Exception x){Engine.report("Vorgang fehlgeschlagen "+x.getClass().getName());failure=x;}
   Exception err=failure;
   SwingUtilities.invokeLater(()->{busy=false;code="";draw();if(err!=null)error(err);});
  });
 }
 void signIn()throws Exception{
  showStatus("Bei Microsoft anmelden");
  try{e.call("account","sign-in");account=e.account();}
  finally{SwingUtilities.invokeLater(()->{code="";draw();});}
  if(account.isBlank())throw new IOException("Bitte erneut anmelden.");
 }
 void play(boolean join){
  async(()->{
   e.ensure();account=e.account();
   if(account.isBlank())signIn();
   e.prepare();e.play(join);
  });
 }
 void browser()throws Exception{
  if(Desktop.isDesktopSupported()&&Desktop.getDesktop().isSupported(Desktop.Action.BROWSE))Desktop.getDesktop().browse(URI.create("https://www.microsoft.com/link"));
  else new ProcessBuilder("xdg-open","https://www.microsoft.com/link").start();
 }
 void openFolder(Path p)throws Exception{
  if(Desktop.isDesktopSupported()&&Desktop.getDesktop().isSupported(Desktop.Action.OPEN))Desktop.getDesktop().open(p.toFile());
  else new ProcessBuilder("xdg-open",p.toString()).start();
 }
 void manage(){
  async(()->{e.ensure();showStatus("Horizon-Verwaltung geöffnet");e.call();account=e.account();});
 }
 JPanel legalPanel(){
  var tabs=new JTabbedPane();
  for(String name:java.util.List.of("Anbieter","Datenschutz","Nutzung","Credits","Quellen")){
   tabs.addTab(name,document(name));
  }
  var licenses=new JPanel(new BorderLayout(0,8));
  var select=new JComboBox<>(Engine.read("legal/index.txt").strip().split("\\R"));
  var content=new JPanel(new BorderLayout());
  Runnable update=()->{
   content.removeAll();
   content.add(document((String)select.getSelectedItem()));
   content.revalidate();content.repaint();
  };
  select.addActionListener(event->update.run());update.run();
  licenses.add(select,"North");licenses.add(content);tabs.addTab("Lizenzen",licenses);
  var all=panel(BG,10);all.add(tabs);
  var bottom=panel(BG,6);
  bottom.add(small("Optionale Abrufe durch den Launcher · gilt für alle Profile"),"North");
  var flags=row();
  String[] keys={"skin","fresh","shader","updates"};
  String[] names={"Skin-Vorschau","Fresh Animations","Shader","Auto-Updates"};
  for(int i=0;i<keys.length;i++){
   String key=keys[i];
   var flag=new JCheckBox(names[i],e.allowed(key));
   flag.setEnabled(!busy);
   flag.addActionListener(x->run(()->{
    String old=conf.getProperty(key);
    conf.setProperty(key,Boolean.toString(flag.isSelected()));
    try{save();e.options.setProperty(key,conf.getProperty(key));}
    catch(Exception failure){
     if(old==null)conf.remove(key);else conf.setProperty(key,old);
     flag.setSelected(e.allowed(key));throw failure;
    }
   }));
   flags.add(flag);
  }
  bottom.add(flags);
  bottom.add(small("Ausgeschaltete Downloads entfernen keine installierten Pakete."),"South");
  all.add(bottom,"South");
  return all;
 }
 JScrollPane document(String name){
  var text=new JTextArea(Engine.read("legal/"+name+".txt"));
  text.setEditable(false);text.setLineWrap(true);text.setWrapStyleWord(true);
  text.setFont(font(14,false));text.setBorder(pad(14,16));text.setCaretPosition(0);
  text.setBackground(CARD);text.setForeground(TEXT);
  return new JScrollPane(text);
 }
 void legal(){
  var d=new JDialog(frame,"UnitedLizard · Rechtliches & Datenschutz",true);
  var wrap=panel(BG,12);wrap.setBorder(pad(16,16));wrap.add(legalPanel());
  wrap.add(row(btn("Datenordner","folder-open",()->openFolder(Engine.root)),btn("Schließen",null,d::dispose)),"South");
  d.setContentPane(wrap);d.setDefaultCloseOperation(WindowConstants.DISPOSE_ON_CLOSE);
  d.setSize(Math.min(864,frame.getWidth()),Math.min(600,frame.getHeight()));
  d.setLocationRelativeTo(frame);d.setVisible(true);
 }
 JPanel nav(){
  var bar=panel(SIDE,10);bar.setBorder(pad(12,14));bar.setPreferredSize(new Dimension(222,0));
  var branding=panel(null,8);branding.add(new JLabel(new ImageIcon(logo.getScaledInstance(78,78,Image.SCALE_SMOOTH))),"North");
  var name=text("UnitedLizard",20,TEXT,true);name.setHorizontalAlignment(0);branding.add(name);var sub=text("L A U N C H E R",11,MUTE,true);sub.setHorizontalAlignment(0);branding.add(sub,"South");bar.add(branding,"North");
  var menu=panel(null,0);menu.setLayout(new BoxLayout(menu,BoxLayout.Y_AXIS));
  for(int i=0;i<5;i++){
   int idx=i;var b=btn(pages[i],images[i],()->{page=idx;draw();});
   b.setHorizontalAlignment(2);b.setBackground(page==i?c(0x302756):SIDE);b.setForeground(page==i?TEXT:MUTE);
   b.setMinimumSize(new Dimension(180,30));b.setMaximumSize(new Dimension(220,40));b.setPreferredSize(new Dimension(190,40));menu.add(b);menu.add(Box.createVerticalStrut(5));
  }
  bar.add(menu);
  var account=btn(this.account.isBlank()?"Anmelden":this.account,"user-round",()->{page=5;draw();});account.setHorizontalAlignment(2);
  bar.add(lines(btn("Rechtliches",null,this::legal),account),"South");return bar;
 }
 JPanel banner(){
  var p=new JPanel(new GridBagLayout()){
   protected void paintComponent(Graphics graphics){
    var g=(Graphics2D)graphics.create();int w=getWidth(),h=getHeight();g.setRenderingHint(RenderingHints.KEY_INTERPOLATION,RenderingHints.VALUE_INTERPOLATION_BILINEAR);g.clip(new java.awt.geom.RoundRectangle2D.Double(0,0,w,h,32,32));
    double scale=Math.max(w/(double)hero.getWidth(),h/(double)hero.getHeight());int sw=(int)Math.ceil(scale*hero.getWidth()),sh=(int)Math.ceil(scale*hero.getHeight());
    g.drawImage(hero,w-sw,(h-sh)/2,sw,sh,null);g.setPaint(new GradientPaint(0,0,new Color(10,7,30,245),w*.75f,0,new Color(8,10,16,0)));g.fillRect(0,0,w,h);
    g.setPaint(new GradientPaint(0,h/3,new Color(0,0,0,0),0,h,new Color(8,4,26,180)));g.fillRect(0,0,w,h);g.dispose();
   }
  };
  GridBagConstraints k=new GridBagConstraints();k.weightx=1;k.gridx=0;k.anchor=GridBagConstraints.WEST;k.insets=new Insets(0,32,4,0);
  p.add(text("U N I T E D L I Z A R D    /    N I G H T",12,c(0xc3b5ff),true),k);
  p.add(text("UnitedLizard-Pack",38,TEXT,true),k);p.add(text("Kompatibel mit Minecraft Java Edition 26.4.1  •  Night 1.1 RC5",15,TEXT,false),k);
  k.insets=new Insets(4,26,0,0);
  var play=btn("Spielen","play",true,()->play(false));play.setPreferredSize(new Dimension(168,48));
  var join=btn("UnitedLizard.net","server",()->play(true));join.setPreferredSize(new Dimension(202,48));
  if(!busy){
    var actions=row(play,join);actions.setMinimumSize(actions.getPreferredSize());p.add(actions,k);
    k.insets=new Insets(1,28,0,0);
    var ping=btn(server,"server",this::query);ping.setFont(font(13,false));ping.setMargin(new Insets(4,8,4,8));
    var changelog=btn("Neu in 1.1","archive",this::changes);changelog.setMargin(new Insets(4,8,4,8));var extras=row(ping,changelog);extras.setMinimumSize(extras.getPreferredSize());p.add(extras,k);
  }
  else{

   if(!code.isBlank()){
    p.add(row(btn("Code  "+code,"copy",true,()->Toolkit.getDefaultToolkit().getSystemClipboard().setContents(new java.awt.datatransfer.StringSelection(code),null)),btn("Microsoft öffnen","arrow-up-right",this::browser)),k);
   }else p.add(text(task,15,TEXT,true),k);
  }
  return p;
 }
 JPanel tile(String glyph,String title,String desc,Job j){
  var p=card(CARD,10);var b=btn(title,glyph,j);b.setHorizontalAlignment(2);b.setBackground(CARD);b.setMargin(new Insets(3,0,3,0));p.add(b,"North");p.add(small(desc));p.setCursor(b.getCursor());p.addMouseListener(new MouseAdapter(){public void mouseClicked(MouseEvent ev){run(j);}});return p;
 }
 void home(){
  body.add(banner());
  var below=panel(null,16);

  var state=card(CARD,14);var info=small(busy?"Bitte geöffnet lassen":account.isBlank()?"Im Spiel mit F8 oder /ul menu öffnen":"Angemeldet als "+account);
  msg=title(busy?task:e.ready()?"Spielbereit":"Lizard-Module integriert");progress=new JProgressBar();progress.setForeground(VIOLET);progress.setIndeterminate(busy&&!GraphicsEnvironment.isHeadless());
  state.add(new JLabel(icon("shield-check")),"West");state.add(lines(msg,busy?progress:info));
  if(!busy)state.add(btn("Konto","user-round",()->go(5)),"East");
  below.add(state,"North");var tiles=panel(null,12);tiles.setLayout(new GridLayout(1,3,12,0));
  tiles.add(tile("layers","Profile","Profil wechseln",()->{page=1;draw();}));
  tiles.add(tile("puzzle","Mods","Auswahl bearbeiten",()->{page=2;draw();}));
  tiles.add(tile("folder-open","Spielhilfe","Tasten und Befehle",this::guide));
  below.add(tiles);body.add(below,"South");
 }
 void guide()throws Exception{
  var t=new JTextArea(Files.readString(Engine.app.resolve("Spielhilfe.txt")),24,64);
  t.setLineWrap(true);t.setWrapStyleWord(true);t.setEditable(false);t.setCaretPosition(0);t.setFont(font(14,false));t.setBorder(pad(12,14));
  JOptionPane.showMessageDialog(frame,new JScrollPane(t),"UnitedLizard • Spielhilfe",JOptionPane.PLAIN_MESSAGE);
 }
 void other()throws Exception{
  if(page==3){log.setEditable(false);log.setLineWrap(true);log.setWrapStyleWord(true);body.add(new JScrollPane(log));return;}
  if(busy){body.add(title("Bitte zuerst den laufenden Vorgang abschließen."),"North");return;}
  var list=panel(BG,0);list.setLayout(new BoxLayout(list,BoxLayout.Y_AXIS));
  if(page==1){
   for(int i=0;i<5;i++){
    String key=Engine.profiles[i];boolean current=e.profile.equals(key);
    var b=btn(current?"Aktiv":"Auswählen","layers",current,()->{
     e.profile=key;conf.setProperty("active",key);save();async(e::ensure);
    });b.setEnabled(!current);
    add(list,Engine.labels[i],"Sichtweite / Simulation   "+Engine.detail[i]+" Chunks",b);
   }
   list.add(small("Jedes Profil hat eigene Welten und Einstellungen."));
  }else if(page==2){
   for(var k:Engine.mods.keySet()){
    boolean on=e.enabled(k);
    add(list,Engine.mods.get(k).getAsString(),on?(k.equals("unitedlizard")?"Aktiv • F8 oder /ul menu":"Aktiv"):"Aus",btn(on?"Deaktivieren":"Aktivieren","puzzle",()->async(()->{e.ensure();e.builtins(k);SwingUtilities.invokeLater(()->go(2));})));
   }
   add(list,"Weitere Mods","Katalog für dieses Profil",btn("Katalog öffnen","arrow-up-right",this::manage));
  }else if(page==4){
   add(list,"Diagnose","Startphasen, Laufzeiten und Fehlercodes",btn("Öffnen","terminal",()->openFolder(createDirectories(Engine.root.resolve("diagnose")))));
   add(list,"Spieldaten","Welten und Ressourcen des Profils",btn("Öffnen","folder-open",()->openFolder(e.game())));
   add(list,"Dateien prüfen und reparieren","Aktives Profil • abweichende Mods werden gesichert",btn("Reparieren","wrench",()->async(()->{Service.repair(e);SwingUtilities.invokeLater(()->JOptionPane.showMessageDialog(frame,"Profil geprüft. Ressourcen werden beim nächsten Spielen geprüft."));})));
   add(list,"Sicherungen","Bis zu sieben Stände pro Profil, ohne Welten",btn("Öffnen","archive",()->openFolder(createDirectories(Service.backups.resolve(e.id())))));
   var choices=new JComboBox<>(Service.CHANNELS);choices.setSelectedItem(branch());
   choices.addActionListener(ev->run(()->{conf.setProperty("channel",choices.getSelectedItem().toString());save();async(()->{checkUpdates(false);e.ensure();});}));
   choices.setEnabled(Service.configured());
   add(list,"Updatekanal",Service.configured()?"Signierte Modpakete beim Start prüfen":"Lokale Ausgabe • Updatequelle fehlt",choices);
   if(Service.configured())add(list,"Updates",news,btn("Jetzt prüfen","cloud-download",()->async(()->{checkUpdates(false);e.ensure();})));
   var toggle=new JCheckBox("Aktiv",Boolean.parseBoolean(conf.getProperty("tray","false")));
   toggle.setEnabled(tray!=null);toggle.addActionListener(ev->run(()->{conf.setProperty("tray",String.valueOf(toggle.isSelected()));save();}));
   add(list,"In den Infobereich minimieren",tray==null?"Vom Desktop nicht unterstützt":"Beim Minimieren das Fenster ausblenden",toggle);
   add(list,"Änderungen","Module und Bedienung",btn("Anzeigen","archive",this::changes));
   add(list,"Horizon 0.2.131","Erweiterte Einstellungen und Updates",btn("Öffnen","settings-2",this::manage));
   add(list,"UnitedLizard Night 1.1 RC5","Inoffizielles Projekt für Minecraft Java Edition",btn("Hinweise","folder-open",()->openFolder(Engine.app)));
  }else{
   add(list,account.isBlank()?"Minecraft Java Edition":account,"Anmeldung direkt bei Microsoft",btn(account.isBlank()?"Anmelden":"Abmelden","user-round",true,()->async(()->{
    if(account.isBlank())signIn();else{e.call("account","sign-out",account);account=e.account();}
   })));
  }
  var wrap=panel(BG,0);wrap.add(list,"North");var scroll=new JScrollPane(wrap);scroll.setBorder(null);scroll.getVerticalScrollBar().setUnitIncrement(20);body.add(scroll);
 }
 void add(JPanel list,String a,String b,JComponent action){
  var line=card(CARD,12);line.add(lines(title(a),small(b)));line.add(action,"East");line.setAlignmentX(0);list.add(line);list.add(Box.createVerticalStrut(12));
 }
 void draw(){
  main.removeAll();main.add(nav(),"West");var outer=panel(BG,10);outer.setBorder(pad(14,24));
  var head=panel(null,10);head.add(text(pages[page],26,TEXT,true));
  var badge=btn(Engine.labels[Arrays.asList(Engine.profiles).indexOf(e.profile)],"layers",()->{page=1;draw();});head.add(badge,"East");outer.add(head,"North");body=panel(BG,16);outer.add(body);
  outer.add(text("<html>Kein offizielles Minecraft-Produkt.<br>Weder von Mojang noch von Microsoft genehmigt oder mit ihnen verbunden.</html>",12,TEXT,false),"South");
  main.add(outer);msg=null;
  if(page==0)home();else run(this::other);main.revalidate();main.repaint();
 }
 static void layout(Container root){root.doLayout();for(var c:root.getComponents())if(c instanceof Container sub)layout(sub);}
 void intro(){
  final long start=System.nanoTime();
  JComponent splash=new JComponent(){
   protected void paintComponent(Graphics graphics){
    float t=Math.min(1f,(System.nanoTime()-start)/1150000000f);
    var g=(Graphics2D)graphics.create();
    int w=getWidth(),h=getHeight(),cx=w/2,cy=h/2;
    g.setRenderingHint(RenderingHints.KEY_INTERPOLATION,RenderingHints.VALUE_INTERPOLATION_BILINEAR);
    g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
    g.setComposite(AlphaComposite.SrcOver.derive(Math.min(1f,(1f-t)*4f)));
    g.setPaint(new GradientPaint(0,0,BG,0,h,c(0x241844)));g.fillRect(0,0,w,h);
    g.setColor(c(0x635995));for(int i=1;i<110;i++)g.fillRect((int)((i*131+t*11)%w),(i*i*73)%h,1+i%2,1+i%2);
    int d=(int)(h*(0.39+0.07*Math.sin(t*1.57)));g.drawImage(logo,cx-d/2,cy-d/2-36,d,d,null);
    g.setColor(TEXT);g.setFont(font(18,true));String label="UnitedLizard Launcher";g.drawString(label,cx-g.getFontMetrics().stringWidth(label)/2,cy+h/4);
    g.setColor(BTN);g.fillRect(cx-120,cy+h/4+20,240,4);g.setColor(VIOLET);g.fillRect(cx-120,cy+h/4+20,Math.min(240,(int)(t*325)),4);g.dispose();
   }};
  frame.setGlassPane(splash);splash.setVisible(true);
  var timer=new javax.swing.Timer(16,event->{if(System.nanoTime()-start>1150000000L){((javax.swing.Timer)event.getSource()).stop();splash.setVisible(false);}else splash.repaint();});
  splash.addMouseListener(new MouseAdapter(){public void mousePressed(MouseEvent e){timer.stop();splash.setVisible(false);}});
  timer.start();
 }
 void init(String[] args)throws Exception{
  stage("Oberfläche wird geladen");
  hero=ImageIO.read(Engine.resource("hero.png"));logo=ImageIO.read(Engine.resource("logo.png"));
  if(exists(prefs))try(var in=newInputStream(prefs)){conf.load(in);}

  e=new Engine();e.options.putAll(conf);String active=conf.getProperty("active","Balanced");
  if(Arrays.asList(Engine.profiles).contains(active))e.profile=active;
  e.info=s->SwingUtilities.invokeLater(()->log.append(s+"\n"));
  e.status=this::showStatus;
  e.login=s->SwingUtilities.invokeLater(()->{code=s;task="Code bei microsoft.com/link eingeben";go(0);run(this::browser);});
  draw();
  if(GraphicsEnvironment.isHeadless()){
   if(!Boolean.getBoolean("ul.preview"))throw new IOException("Grafische Sitzung erforderlich");
   main.setSize(1120,704);for(page=0;page<6;page++){draw();layout(main);var result=new BufferedImage(1120,704,BufferedImage.TYPE_INT_RGB);var g=result.createGraphics();main.printAll(g);g.dispose();ImageIO.write(result,"png",new File("preview"+page+".png"));}return;
  }
  frame=new JFrame("UnitedLizard Launcher");frame.setIconImages(java.util.List.of(logo,logo.getScaledInstance(64,64,Image.SCALE_SMOOTH),logo.getScaledInstance(32,32,Image.SCALE_SMOOTH),logo.getScaledInstance(16,16,Image.SCALE_SMOOTH)));frame.setContentPane(main);frame.setDefaultCloseOperation(JFrame.DO_NOTHING_ON_CLOSE);

  frame.addWindowListener(new WindowAdapter(){public void windowClosing(WindowEvent ev){
   if(busy&&code.isBlank()){frame.setState(Frame.ICONIFIED);return;}
   if(e.child!=null&&busy)e.child.destroy();
   System.exit(0);
  }});
  frame.setMinimumSize(new Dimension(934,626));frame.setSize(1120,738);intro();
  frame.addWindowListener(new WindowAdapter(){public void windowOpened(WindowEvent e){stage("Fenster geöffnet");}});
  reveal();listenForActivation();traySetup();
  frame.addWindowStateListener(event->{if(tray!=null && Boolean.parseBoolean(conf.getProperty("tray","false"))&&(event.getNewState()&Frame.ICONIFIED)!=0)frame.setVisible(false);});
  async(()->{checkUpdates(true);if(isRegularFile(Engine.exe))account=e.account();});
 }
 public static void main(String[] args)throws Exception{
  Thread.setDefaultUncaughtExceptionHandler((thread,error)->{
   Engine.report("Fehler "+error.getClass().getName()+" "+Arrays.stream(error.getStackTrace()).limit(6).toList());
   System.err.println("Launcher · "+error.getClass().getName());
  });
  stage("Java "+Runtime.version()+" | Kompatibilitätsmodus "+Boolean.getBoolean("ul.safe"));
  if(GraphicsEnvironment.isHeadless() && !Boolean.getBoolean("ul.preview"))throw new IOException("Keine grafische Sitzung erreichbar. DISPLAY und XWayland prüfen.");
  FlatDarkLaf.setup();UIManager.put("Button.arc",4);UIManager.put("Button.borderWidth",0);UIManager.put("Button.focusWidth",0);UIManager.put("Component.accentColor",VIOLET);UIManager.put("Panel.background",BG);
  createDirectories(Engine.root);channel=FileChannel.open(Engine.root.resolve(".lock"),StandardOpenOption.CREATE,StandardOpenOption.WRITE);lock=channel.tryLock();
  if(lock==null){
   stage("Launcher läuft bereits. Fordere Fenster an.");
   try{createFile(activate);}catch(FileAlreadyExistsException ignored){}
   for(int i=0;i<30 && exists(activate);i++)Thread.sleep(100);
   if(exists(activate))JOptionPane.showMessageDialog(null,"Ein früherer Launcher läuft und reagiert nicht. Bitte das Spiel speichern und den alten Launcher schließen.");
   return;
  }
  deleteIfExists(activate);stage("Startfreigabe erhalten");
  SwingUtilities.invokeLater(()->{try{new Launcher().init(args);}catch(Exception ex){System.err.println("Start · "+ex.getClass().getName());if(!GraphicsEnvironment.isHeadless())JOptionPane.showMessageDialog(null,ex.toString());System.exit(1);}});
 }
}
