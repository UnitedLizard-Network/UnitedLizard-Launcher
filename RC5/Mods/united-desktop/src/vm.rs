use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
struct Op {
    line: usize,
    name: String,
    arg: String,
    n: usize,
}
#[derive(Clone, Default)]
pub struct Vm {
    pub sim: bool,
    ops: Vec<Op>,
    pc: usize,
    wait: usize,
    counts: BTreeMap<usize, usize>,
    vars: BTreeMap<String, String>,
    held: Vec<String>,
    cool: usize,
    pub debug: bool,
    pub paused: bool,
}
pub const COMMANDS: &[&str] = &[
    "LOG", "NOTIFY", "ECHO", "CHAT", "WAIT", "SLOT", "KEY", "KEYDOWN", "KEYUP", "SET", "DO",
    "LOOP", "IF", "ELSE", "ENDIF", "STOP",
];
fn clean(s: &str) -> &str {
    let s = s.trim();
    s.strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .unwrap_or(s)
}
fn cmp(s: &str) -> Option<(&str, &str, &str)> {
    for op in ["==", "!=", "<=", ">=", "<", ">"] {
        if let Some((a, b)) = s.split_once(op) {
            if !a.is_empty() && !b.is_empty() {
                return Some((clean(a), op, clean(b)));
            }
        }
    }
    None
}
fn number(s: &str, max: usize) -> Option<usize> {
    s.parse().ok().filter(|v| (1..=max).contains(v))
}
fn duration(s: &str) -> Option<usize> {
    let v = s.to_ascii_lowercase();
    if let Some(t) = v.strip_suffix("ms") {
        return Some(number(t, 3600000)?.div_ceil(50));
    }
    if let Some(t) = v.strip_suffix('t') {
        return number(t, 72000);
    }
    Some(number(v.strip_suffix('s').unwrap_or(&v), 3600)? * 20)
}
impl Vm {
    pub fn compile(src: &str) -> Result<Self, String> {
        if src.len() > 8192 {
            return Err("Maximal 8192 Bytes".into());
        }
        let mut v = Self::default();
        let mut stack = vec![];
        let mut q = false;
        let original = src;
        let mut src = src.trim();
        let wrapped = src.starts_with("$${");
        if wrapped {
            src = src[3..].strip_suffix("}$$").ok_or("Abschluss }$$ fehlt")?;
        }
        for (i, s) in src
            .split(|c| {
                if c == '"' {
                    q = !q;
                }
                !q && matches!(c, ';' | '\n' | '|')
            })
            .enumerate()
        {
            let s = s.trim();
            if s.is_empty() || s.starts_with("//") {
                continue;
            }
            let line = original[..(s.as_ptr() as usize - original.as_ptr() as usize)]
                .matches('\n')
                .count()
                + 1;
            let err = format!("Zeile {line} • Schritt {} prüfen", i + 1);
            let (name, arg) = if let Some((n, a)) = s.split_once('(') {
                (
                    n.trim().to_ascii_uppercase(),
                    clean(a.strip_suffix(')').ok_or(&err)?).to_string(),
                )
            } else if matches!(
                s.to_ascii_uppercase().as_str(),
                "STOP" | "ELSE" | "LOOP" | "ENDIF"
            ) {
                (s.to_ascii_uppercase(), String::new())
            } else if !wrapped || s.starts_with('/') {
                ("ECHO".to_owned(), clean(s).into())
            } else {
                return Err(err);
            };
            let mut op = Op {
                line,
                name,
                arg,
                n: 0,
            };
            let a = &op.arg;
            let pc = v.ops.len();
            match op.name.as_str() {
                "WAIT" => op.n = duration(a).ok_or(&err)?,
                "SLOT" => op.n = number(a, 9).ok_or(&err)?,
                "LOG" | "NOTIFY" | "ECHO" | "CHAT" if !a.is_empty() => (),
                "KEY" | "KEYDOWN" | "KEYUP"
                    if [
                        "forward", "back", "left", "right", "jump", "sneak", "sprint", "use",
                        "attack",
                    ]
                    .contains(&a.to_ascii_lowercase().as_str()) =>
                {
                    op.arg = format!("key.{}", a.to_ascii_lowercase())
                }
                "SET"
                    if a.split_once(',').is_some_and(|(k, _)| {
                        !k.is_empty()
                            && k.chars().enumerate().all(|(i, c)| {
                                c == '_' || c.is_ascii_alphabetic() || i > 0 && c.is_ascii_digit()
                            })
                    }) =>
                {
                    ()
                }
                "IF" if cmp(a).is_some() => stack.push(pc),
                "DO" => {
                    if !a.is_empty() {
                        op.n = number(a, 10000).ok_or(&err)?
                    }
                    stack.push(pc)
                }
                "LOOP" | "ELSE" | "ENDIF" if a.is_empty() => {
                    let j = stack.pop().ok_or(&err)?;
                    let prev = &mut v.ops[j];
                    match (prev.name.as_str(), op.name.as_str()) {
                        ("DO", "LOOP") => op.n = j,
                        ("IF", "ELSE") => {
                            prev.n = pc + 1;
                            stack.push(pc)
                        }
                        ("IF" | "ELSE", "ENDIF") => prev.n = pc + 1,
                        _ => return Err(err),
                    }
                }
                "STOP" if a.is_empty() => (),
                _ => return Err(err),
            }
            v.ops.push(op);
        }
        if q || !stack.is_empty() || v.ops.is_empty() {
            return Err(format!(
                "Zeile {} • Skript leer oder Block offen",
                stack
                    .last()
                    .and_then(|i| v.ops.get(*i))
                    .map_or(1, |o| o.line)
            ));
        }
        Ok(v)
    }
    pub fn line(&self) -> Option<usize> {
        self.ops.get(self.pc).map(|o| o.line)
    }
    pub fn reset_delay(&mut self) {
        self.wait = 0;
        self.cool = 0;
    }
    pub fn inspect(&self) -> String {
        let values = self
            .vars
            .iter()
            .take(3)
            .map(|(k, v)| format!("{k}={}", v.chars().take(12).collect::<String>()))
            .collect::<Vec<_>>();
        format!(
            "Schritt {}    {}    {}",
            self.pc + 1,
            self.ops.get(self.pc).map_or("Ende", |op| op.name.as_str()),
            values.join("   ")
        )
    }
    pub fn status(&self) -> String {
        format!(
            "{}/{}  {}",
            self.pc,
            self.ops.len(),
            self.ops.get(self.pc).map_or("Ende", |o| o.name.as_str())
        )
    }
    fn expand(&self, h: &dyn ClientHost, s: &str) -> Result<String, String> {
        let mut out = String::new();
        let mut rest = s;
        while let Some((l, r)) = rest.split_once('%') {
            out.push_str(l);
            let Some((key, tail)) = r.split_once('%') else {
                out.push('%');
                rest = r;
                break;
            };
            let k = key.to_ascii_uppercase();
            let val = self
                .vars
                .get(&k)
                .cloned()
                .or_else(|| {
                    if self.sim {
                        return Some(
                            match k.as_str() {
                                "X" => "128",
                                "Y" => "72",
                                "Z" => "-346",
                                "HEALTH" => "8",
                                "HUNGER" => "16",
                                "PLAYER" | "NAME" => "Demo",
                                "SERVER" => "Demo",
                                "SLOT" => "2",
                                _ => return None,
                            }
                            .into(),
                        );
                    }
                    let p = h.local_player()?;
                    Some(match k.as_str() {
                        "PLAYER" | "NAME" => p.name(h)?,
                        "X" | "Y" | "Z" => player(h)?[match k.as_str() {
                            "X" => 0,
                            "Y" => 1,
                            _ => 2,
                        }]
                        .floor()
                        .to_string(),
                        "HEALTH" => h.living(p.entity())?.health(h)?.to_string(),
                        "HUNGER" => p.food(h)?.level.to_string(),
                        "SLOT" => (p.selected_slot(h)? + 1).to_string(),
                        "SERVER" => h.server_connection_type().map(|t| format!("{t:?}"))?,
                        _ => return None,
                    })
                })
                .ok_or_else(|| format!("Variable {key} fehlt"))?;
            out.push_str(&val);
            if out.len() > 8192 {
                return Err("Text zu lang".into());
            }
            rest = tail;
        }
        out.push_str(rest);
        if out.len() > 8192 {
            return Err("Text zu lang".into());
        }
        Ok(out)
    }
    pub fn stop(&mut self, h: &mut dyn ClientHost) {
        for k in self.held.drain(..) {
            let _ = h.set_mapping_down(&k, false);
        }
        *self = Self::default();
    }
    pub fn running(&self) -> bool {
        !self.ops.is_empty()
    }
    pub fn tick(&mut self, h: &mut dyn ClientHost) -> Result<bool, String> {
        if self.paused {
            return Ok(true);
        }
        self.cool = self.cool.saturating_sub(1);
        if self.wait > 0 {
            self.wait -= 1;
            if self.wait > 0 && !self.debug {
                return Ok(true);
            }
        }
        for _ in 0..if self.debug { 1 } else { 64 } {
            let Some(o) = self.ops.get(self.pc) else {
                return Ok(false);
            };
            self.pc += 1;
            let a = o.arg.as_str();
            if self.sim
                && !matches!(
                    o.name.as_str(),
                    "IF" | "ELSE" | "ENDIF" | "DO" | "LOOP" | "STOP" | "SET"
                )
            {
                if matches!(o.name.as_str(), "CHAT" | "ECHO" | "LOG" | "NOTIFY") {
                    let _ = self.expand(h, a)?;
                }
                continue;
            }
            match o.name.as_str() {
                "STOP" => return Ok(false),
                "LOG" => {
                    let v = self.expand(h, a)?;
                    chat(h, v)
                }
                "NOTIFY" => {
                    let v = self.expand(h, a)?;
                    say(h, v)
                }
                "WAIT" => {
                    self.wait = o.n;
                    break;
                }
                "SLOT" => {
                    let _ = h.select_hotbar_slot((o.n - 1) as u8);
                }
                "ECHO" | "CHAT" => {
                    if self.cool > 0 {
                        self.pc -= 1;
                        break;
                    }
                    let msg = self.expand(h, a)?;
                    h.send_chat(&msg)?;
                    self.cool = 20;
                    break;
                }
                "SET" => {
                    let (k, x) = a.split_once(',').unwrap();
                    let value = self.expand(h, clean(x))?;
                    if self.vars.values().map(String::len).sum::<usize>() + value.len() > 65536 {
                        return Err("Variablenspeicher voll".into());
                    }
                    self.vars.insert(k.to_ascii_uppercase(), value);
                }
                "IF" => {
                    let (l, op, r) = cmp(a).unwrap();
                    let x = self.expand(h, l)?;
                    let y = self.expand(h, r)?;
                    let parse = |s: &str| s.parse::<f64>().map_err(|_| "Zahl erwartet");
                    if !match op {
                        "==" => x == y,
                        "!=" => x != y,
                        ">" => parse(&x)? > parse(&y)?,
                        "<" => parse(&x)? < parse(&y)?,
                        ">=" => parse(&x)? >= parse(&y)?,
                        _ => parse(&x)? <= parse(&y)?,
                    } {
                        self.pc = o.n
                    }
                }
                "ELSE" => self.pc = o.n,
                "DO" => {
                    self.counts.insert(self.pc - 1, o.n);
                }
                "LOOP" => {
                    let left = self.counts.get_mut(&o.n).unwrap();
                    if *left != 1 {
                        *left = left.saturating_sub(1);
                        self.pc = o.n + 1
                    }
                }
                "KEY" => {
                    h.click_mapping(a).map_err(|_| "Taste nicht verfügbar")?;
                    break;
                }
                "KEYDOWN" | "KEYUP" => {
                    let down = o.name == "KEYDOWN";
                    h.set_mapping_down(a, down)
                        .map_err(|_| "Taste nicht verfügbar")?;
                    self.held.retain(|k| k != a);
                    if down {
                        self.held.push(a.into())
                    }
                }
                _ => (),
            }
        }
        self.paused = self.debug;
        Ok(self.pc < self.ops.len() || self.wait > 0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn syntax() {
        for s in [
            "$$\u{7b}DO(2)|IF(%HEALTH%<10);LOG(\"a;b\");ELSE;WAIT(100ms);ENDIF;LOOP}$$",
            "KEYDOWN(jump);WAIT(3t);KEYUP(jump);STOP",
            "SET(a,2);DO();SLOT(2);LOOP",
        ] {
            assert!(Vm::compile(s).is_ok(), "{s}")
        }
        for s in [
            "IF(2)",
            "DO(0)",
            "ELSE",
            "DO(2);ENDIF",
            "LOG(\"x)",
            "SLOT(10)",
            "WAIT(0)",
            "JUNK()",
            "KEY(bad)",
        ] {
            assert!(Vm::compile(s).is_err())
        }
    }
    #[test]
    fn jumps() {
        let v = Vm::compile("IF(1==2);DO(2);LOG(a);LOOP;ELSE;LOG(b);ENDIF").unwrap();
        assert_eq!((v.ops[0].n, v.ops[3].n, v.ops[4].n), (5, 1, 7));
        assert_eq!(duration("51ms"), Some(2));
    }
}
