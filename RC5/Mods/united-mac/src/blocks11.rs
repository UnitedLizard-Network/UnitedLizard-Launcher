const PARTS: [(&str, &str); 12] = [
    ("Bedingung", "IF(%HEALTH%<10)\nNOTIFY(Warnung)\nENDIF"),
    ("Variable", "SET(limit,10)"),
    ("Warten", "WAIT(500ms)"),
    ("Schleife", "DO(2)\nWAIT(1s)\nLOOP"),
    ("Hinweis", "NOTIFY(Hallo)"),
    ("Protokoll", "LOG(%PLAYER%)"),
    ("Taste", "KEY(jump)"),
    ("Hotbar", "SLOT(1)"),
    ("Chat", "CHAT(Hallo)"),
    ("Position", "LOG(%X% %Y% %Z%)"),
    ("Stopp", "STOP"),
    ("Sonst", "ELSE"),
];
const FOLDERS: [&str; 4] = ["Alle", "Spiel", "Bauen", "Privat"];
fn server_file(h: &dyn ClientHost) -> Option<String> {
    let server = h.client_session().client_server()?;
    let key = server.address.or(server.save_folder)?;
    Some(format!(
        "server-{:016x}.txt",
        key.bytes()
            .fold(0xcbf29ce484222325u64, |a, b| (a ^ b as u64)
                .wrapping_mul(0x100000001b3))
    ))
}
impl Ui {
    fn block_view(&mut self, p: &mut Paint<'_>) {
        let bg = 0xff19152e;
        let dark = 0xff27213e;
        for (x, w) in [(16., 103.), (124., 217.), (346., 117.)] {
            p.fill([x, 66., w, 177.], bg);
        }
        self.text_mouse.compact(
            p,
            [20., 71., 95., 14.],
            3,
            &self.argument,
            "Makro suchen …",
            dark,
            WHITE,
            (self.focus == 3).then_some(&self.net_input),
        );
        p.chip(
            [20., 88., 62., 13.],
            FOLDERS[self.folder],
            "filterfolder",
            dark,
            ORANGE,
        );
        p.chip([84., 88., 31., 13.], "+ Neu", "new", dark, WHITE);
        let rows: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                (self.folder == 0 || self.tags[*i] == self.folder)
                    && e.name
                        .to_lowercase()
                        .contains(&self.argument.to_lowercase())
            })
            .collect();
        for (j, (i, e)) in rows.iter().enumerate() {
            p.chip(
                [20., 104. + j as f32 * 11.3, 95., 10.6],
                &e.name,
                format!("entry:{i}"),
                if *i == self.index { VIOLET } else { dark },
                WHITE,
            );
        }
        let ent = &self.entries[self.index];
        self.text_mouse.compact(
            p,
            [128., 70., 100., 15.],
            2,
            &ent.name,
            "",
            dark,
            WHITE,
            (self.focus == 2).then_some(&self.net_input),
        );
        p.chip(
            [230., 70., 50., 15.],
            FOLDERS[self.tags[self.index]],
            "tagfolder",
            dark,
            ORANGE,
        );
        p.chip(
            [282., 70., 55., 15.],
            &format!("Taste {}", night::short(&ent.key)),
            "capture",
            dark,
            WHITE,
        );
        let count = ent.code.split('\n').count();
        let first = self.block_offset.min(count.saturating_sub(1));
        let mut indent = 0usize;
        for (i, line) in ent.code.split('\n').enumerate().take(first + 6) {
            let k = line
                .trim()
                .split('(')
                .next()
                .unwrap_or("")
                .to_ascii_uppercase();
            if matches!(k.as_str(), "LOOP" | "ELSE" | "ENDIF") {
                indent = indent.saturating_sub(1);
            }
            if i >= first {
                let y = 89. + (i - first) as f32 * 16.5;
                let off = (indent.min(3) * 6) as f32;
                let hue = match k.as_str() {
                    "IF" | "ELSE" | "ENDIF" | "DO" | "LOOP" => 0xffffbb72,
                    "CHAT" | "ECHO" => 0xffff7e98,
                    "NOTIFY" | "LOG" => 0xff68dbb3,
                    _ => ORANGE,
                };
                p.chip(
                    [128. + off, y, 190. - off, 15.],
                    &format!(
                        "{:02}   {}",
                        i + 1,
                        if line.is_empty() {
                            "Zeile anklicken"
                        } else {
                            line.trim()
                        }
                    ),
                    format!("bline:{i}"),
                    if self.sim_line == Some(i + 1) {
                        0xff513899
                    } else {
                        dark
                    },
                    WHITE,
                );
                p.fill([128. + off, y, 1.5, 15.], hue);
                p.chip(
                    [320., y, 17., 15.],
                    "×",
                    format!("bdelete:{i}"),
                    dark,
                    0xffffa99a,
                );
            }
            if matches!(k.as_str(), "IF" | "ELSE" | "DO") {
                indent += 1;
            }
        }
        for (i, (l, a)) in [
            ("<", "bprev"),
            (">", "bnext"),
            ("Schritt", "simstep"),
            ("Testlauf", "simrun"),
            ("Speichern", "save"),
        ]
        .iter()
        .enumerate()
        {
            let x = [128., 149., 170., 222., 277.][i];
            p.chip(
                [x, 190., [19., 19., 50., 53., 60.][i], 15.],
                l,
                *a,
                if i == 4 { VIOLET } else { dark },
                WHITE,
            );
        }
        p.label(
            [128., 207., 209., 14.],
            if self.trace.is_empty() {
                "Simulation • keine Spielaktionen"
            } else {
                &self.trace
            },
            0.75,
            ORANGE,
        );
        p.chip(
            [128., 224., 91., 14.],
            "Im Rad belegen",
            "wheelmacro",
            dark,
            WHITE,
        );
        p.chip(
            [221., 224., 116., 14.],
            "Profil für diesen Server",
            "bindserver",
            dark,
            WHITE,
        );
        p.text(352., 72., "Bausteine", WHITE, 0.94);
        for (i, (name, _)) in PARTS.iter().enumerate() {
            p.chip(
                [351., 87. + i as f32 * 12.7, 107., 12.],
                name,
                format!("part:{i}"),
                dark,
                WHITE,
            );
        }
    }
    fn change_line(&mut self, src: Option<usize>, at: usize, part: Option<usize>) {
        let mut lines: Vec<_> = self.entries[self.index]
            .code
            .split('\n')
            .map(String::from)
            .collect();
        let mut to = at;
        if let Some(i) = src {
            if i >= lines.len() {
                return;
            }
            let v = lines.remove(i);
            if at != usize::MAX {
                to = to.min(lines.len());
                lines.insert(to, v);
            }
        }
        if let Some(k) = part {
            if lines.len() == 1 && lines[0].is_empty() {
                lines.clear()
            }
            to = to.min(lines.len());
            lines.insert(to, PARTS[k].1.into());
        }
        let text = lines.join("\n");
        if text.len() > 8192 {
            self.note = "Maximal 8192 Bytes".into();
            return;
        }
        self.checkpoint();
        self.entries[self.index].code = text;
        self.cursor = 0;
        self.dirty = self.saved != self.entries;
        self.sim_line = None;
        self.trace.clear();
        self.focus = 0;
        self.block_offset = self.block_offset.min(lines.len().saturating_sub(1));
    }
    fn macro_action(&mut self, h: &mut dyn ClientHost, cmd: &str, n: usize) -> bool {
        let i = self.index;
        match cmd {
            "mode" => {
                self.blocks ^= true;
                self.focus = 0;
                self.argument.clear();
                self.block_offset = 0;
            }
            "filterfolder" => {
                self.folder = (self.folder + 1) % 4;
                self.argument.clear();
                self.focus = 0;
            }
            "tagfolder" => {
                self.tags[i] = self.tags[i] % 3 + 1;
                self.folder = 0;
                let _ = h.data_files().write(
                    &path(&format!("folders-{}.bin", self.profile)),
                    &self.tags.map(|x| x as u8),
                );
            }
            "bprev" => self.block_offset = self.block_offset.saturating_sub(5),
            "bnext" => {
                if self.entries[i].code.split('\n').count() > self.block_offset + 6 {
                    self.block_offset += 5;
                }
            }
            "bdelete" => self.change_line(Some(n), usize::MAX, None),
            "bline" => {
                self.cursor = position(&self.entries[i].code, n, 0);
                self.focus = 1;
                self.blocks = false;
            }
            "part" => self.change_line(None, usize::MAX, Some(n)),
            "wheelmacro" => {
                self.open(h, 12);
                self.sheet = 1;
                self.note = "Feld wählen und Makro zuweisen".into();
            }
            "bindserver" => {
                if let Some(file) = server_file(h) {
                    let old = read(h, &file);
                    let val = if old == self.profile.to_string() {
                        String::new()
                    } else {
                        self.profile.to_string()
                    };
                    self.note = if h.data_files().write(&path(&file), val.as_bytes()).is_err() {
                        "Speichern fehlgeschlagen"
                    } else if val.is_empty() {
                        "Serverprofil gelöst"
                    } else {
                        "Aktives Profil für diesen Server vorgemerkt"
                    }
                    .into();
                } else {
                    self.note = "Erst eine Welt betreten".into();
                }
            }
            "simrun" | "simstep" => {
                let source = &self.entries[i].code;
                let run = cmd == "simrun";
                if run
                    || self
                        .simulation
                        .as_ref()
                        .is_none_or(|(old, _)| old != source)
                {
                    match Vm::compile(source) {
                        Ok(mut vm) => {
                            vm.sim = true;
                            vm.debug = true;
                            self.simulation = Some((source.clone(), vm))
                        }
                        Err(e) => {
                            self.trace = e.clone();
                            self.note = e;
                            self.simulation = None;
                            return true;
                        }
                    }
                }
                let vm = &mut self.simulation.as_mut().unwrap().1;
                let mut finish = false;
                for _ in 0..if run { 128 } else { 1 } {
                    vm.paused = false;
                    vm.reset_delay();
                    self.sim_line = vm.line();
                    self.trace = vm.status();
                    match vm.tick(h) {
                        Ok(true) => (),
                        Ok(false) => {
                            finish = true;
                            break;
                        }
                        Err(err) => {
                            self.trace = err;
                            finish = true;
                            break;
                        }
                    }
                }
                self.note = if finish {
                    "Simulation beendet".into()
                } else if run {
                    "Limit von 128 Schritten erreicht".into()
                } else {
                    vm.inspect()
                };
                self.block_offset = self.sim_line.unwrap_or(1).saturating_sub(1) / 6 * 6;
                if finish {
                    self.simulation = None;
                }
            }
            _ => return false,
        }
        true
    }
}
#[cfg(test)]
mod editor11tests {
    use super::*;
    #[test]
    fn block_preserves_text() {
        let mut u = Ui::default();
        u.entries = vec![Entry::default(); 12];
        u.entries[0].code = "LOG(Ä)\nCUSTOM(2)\nSTOP".into();
        u.change_line(Some(0), 1, None);
        assert_eq!(u.entries[0].code, "CUSTOM(2)\nLOG(Ä)\nSTOP");
        u.rewind(false);
        assert_eq!(u.entries[0].code, "LOG(Ä)\nCUSTOM(2)\nSTOP");
    }
}
