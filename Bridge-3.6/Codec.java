package de.unitedlizard;
import java.nio.charset.StandardCharsets;
import java.io.ByteArrayOutputStream;
public final class Codec{
 public static byte[] encode(String s){
  byte[] bytes=s.getBytes(StandardCharsets.UTF_8);int n=bytes.length;
  if(s.length()>2048)throw new IllegalArgumentException();
  var out=new ByteArrayOutputStream();while(n>=128){out.write(n|128);n>>>=7;}out.write(n);out.writeBytes(bytes);return out.toByteArray();
 }
 public static String decode(byte[] wire){
  int n=0;for(int i=0;i<2&&i<wire.length;i++){n|=(wire[i]&127)<<(7*i);
   if(wire[i]>=0&&n==wire.length-i-1)return new String(wire,i+1,n,StandardCharsets.UTF_8);
   if(wire[i]>=0)break;
  }throw new IllegalArgumentException();
 }
}
