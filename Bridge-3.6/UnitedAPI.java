package de.unitedlizard;
import org.bukkit.entity.Player;
import java.util.function.Consumer;
public interface UnitedAPI{
 void registerAction(String name,java.util.function.BiConsumer<Player,Player> handler);
 void card(Player p,String label,int value,int total);
 void scene(Player p,String name);
 String version(Player p);
 void alert(Player p,String text);
 void ask(Player p,String question,Consumer<String> answer);
 boolean allowed(Player p,String feature);
 void balance(Player p,String currency,double amount);
}
