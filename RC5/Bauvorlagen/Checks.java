import java.nio.file.*;
import java.util.*;
import java.io.*;
class Checks {
 public static void main(String[] args)throws Exception{
  Engine e=new Engine();Files.createDirectories(e.game());e.builtins("");
  Path path=e.game().resolve("horizon-mods/unitedlizard.hmod");
  var time=Files.getLastModifiedTime(path);
  e.builtins("");if(!time.equals(Files.getLastModifiedTime(path)))throw new AssertionError();
  try{Engine.install(path,"bad",()->new ByteArrayInputStream(new byte[5]));throw new AssertionError();}catch(IOException ok){}
  if(!Files.getLastModifiedTime(path).equals(time))throw new AssertionError();
  Files.writeString(path,"sample");e.builtins("");
  if(Files.size(path)<1024)throw new AssertionError();
  Engine.report("Test");
  System.out.println("OK Idempotenz, Prüfsummen, Wiederherstellung, Diagnose");
 }
}
