// Carets and selection anchors are UTF-8 byte offsets. The host only grants one
// operation during the matching key or context menu callback, never during a tick.
fn span(text: &str, cursor: usize, anchor: Option<usize>) -> std::ops::Range<usize> {
    let c = text.floor_char_boundary(cursor);
    let a = text.floor_char_boundary(anchor.unwrap_or(c));
    a.min(c)..a.max(c)
}

impl Ui {
    fn copy_value(&self, selection_only: bool) -> Option<&str> {
        let (text, sel) = match (self.page, self.focus) {
            (8, 3) => (
                &self.argument,
                span(&self.argument, self.net_input.cursor, self.net_input.anchor),
            ),
            (6, 1) if !self.blocks => {
                let code = &self.entries.get(self.index)?.code;
                (code, span(code, self.cursor, self.code_anchor))
            }
            (6, 2) | (6, 3) if self.focus == 2 || self.blocks => {
                let text = if self.focus == 2 {
                    &self.entries.get(self.index)?.name
                } else {
                    &self.argument
                };
                (
                    text,
                    span(text, self.net_input.cursor, self.net_input.anchor),
                )
            }
            _ => return None,
        };
        Some(if sel.is_empty() && !selection_only {
            text
        } else {
            &text[sel]
        })
    }

    fn editor_shortcut(&mut self, _h: &dyn ClientHost, key: &str) {
        let Some(value) = self.copy_value(key == "x") else {
            self.note = "Zuerst ein Textfeld anklicken".into();
            return;
        };
        if key == "c" || key == "x" {
            if value.is_empty() {
                self.note = if key == "x" {
                    "Zum Ausschneiden zuerst Text markieren"
                } else {
                    "Das Textfeld ist leer"
                }
                .into();
            } else if value.len() > 32768 {
                self.note = "Maximal 32 KiB".into();
            } else {
                self.local_clipboard = Some(value.to_owned());
                if key == "x" {
                if self.focus == 1 {
                    self.replace_code("");
                } else {
                    self.network_key("delete", 0);
                }
                self.note = "Ausgeschnitten".into();
            } else {
                self.note = "Im Spiel kopiert".into();
                }
            }
        } else if let Some(text) = self.local_clipboard.clone() {
            self.paste_value(&text)
        } else {
            self.note = "Einfügen nicht verfügbar oder Text zu groß".into()
        }
    }

    fn paste_value(&mut self, text: &str) {
        let multiline = self.page == 6 && self.focus == 1 && !self.blocks;
        let mut clean = text.replace("\r\n", "\n").replace('\r', "\n");
        if !multiline {
            clean = clean.replace(['\n', '\t'], " ");
        }
        clean.retain(|c| !c.is_control() || matches!(c, '\n' | '\t'));
        if clean.is_empty() {
            self.note = "Kein Text zum Einfügen".into();
            return;
        }
        if self.page == 8 && self.focus == 3 {
            self.network_insert(&clean);
        } else if multiline {
            self.replace_code(&clean);
        } else if self.page == 6 && (self.focus == 2 || self.focus == 3 && self.blocks) {
            let limit = if self.focus == 2 { 47 } else { 200 };
            let field = if self.focus == 2 {
                &mut self.entries[self.index].name
            } else {
                &mut self.argument
            };
            let range = span(field, self.net_input.cursor, self.net_input.anchor);
            if clean.len() + field.len() - range.len() > limit {
                self.note = "Text für dieses Feld zu lang".into();
                return;
            }
            self.net_input.cursor = range.start + clean.len();
            self.net_input.anchor = None;
            field.replace_range(range, &clean);
            self.dirty |= self.focus == 2;
            self.note.clear();
        }
    }

    fn replace_code(&mut self, text: &str) {
        let code = &self.entries[self.index].code;
        let range = span(code, self.cursor, self.code_anchor);
        if code.len() - range.len() + text.len() > 8192 {
            self.note = "Makro zu lang • maximal 8192 Bytes".into();
            return;
        }
        if range.is_empty() && text.is_empty() {
            return;
        }
        self.checkpoint();
        self.cursor = range.start + text.len();
        self.entries[self.index].code.replace_range(range, text);
        self.code_anchor = None;
        self.dirty = true;
        self.note.clear();
    }
}
#[cfg(test)]
mod clipboard_tests {
    use super::*;
    use std::cell::RefCell;
    #[derive(Default)]
    pub(super) struct Clipboard(RefCell<Option<String>>);
    impl Host for Clipboard {}
    mod_api::impl_host_areas!(Clipboard);
    impl ClientHost for Clipboard {}
    mod_api::impl_client_host_areas!(Clipboard, except(client_input));
    impl mod_api::prelude::ClientInputClientHost for Clipboard {
        fn editor_copy_text(&self, v: &str) -> bool {
            self.0.replace(Some(v.to_owned()));
            true
        }
        fn editor_paste_text(&self) -> Option<String> {
            self.0.borrow().clone()
        }
    }

    #[test]
    fn network_selection_and_paste() {
        let mut u = Ui::default();
        let h = Clipboard::default();
        u.page(8);
        u.insert("Mira 🦎");
        u.press(&h, "key.keyboard.left", 1);
        u.press(&h, "key.keyboard.c", 2);
        assert_eq!(h.0.borrow().as_deref(), Some("🦎"));
        h.0.replace(Some("Grüße\r\nElla".into()));
        u.press(&h, "key.keyboard.v", 2);
        assert_eq!(u.argument, "Mira Grüße Ella");
        u.press(&h, "c", 2);
        assert_eq!(h.0.borrow().as_deref(), Some("Mira Grüße Ella"));
        u.press(&h, "a", 2);
        h.0.replace(Some("x".repeat(201)));
        u.press(&h, "v", 2);
        assert_eq!(u.argument, "Mira Grüße Ella");
        h.0.replace(Some("OK".into()));
        u.press(&h, "v", 2);
        assert_eq!(u.argument, "OK");
        assert!(u.pending.is_empty());
    }
    #[test]
    fn unfocused_and_modified_shortcuts_do_nothing() {
        let mut u = Ui::default();
        let h = Clipboard(RefCell::new(Some("private".to_string())));
        u.page(8);
        u.insert("draft");
        u.press(&h, "v", 2 | 4);
        u.press(&h, "c", 2 | 1);
        u.focus = 0;
        u.press(&h, "c", 2);
        u.press(&h, "v", 2);
        u.page(6);
        u.press(&h, "c", 2);
        u.press(&h, "v", 2);
        assert!(u.pending.is_empty());
        assert_eq!(h.0.borrow().as_deref(), Some("private"));
    }

    #[test]
    fn macro_clipboard_undo_and_limits() {
        let mut u = Ui {
            entries: vec![Entry::default()],
            ..Default::default()
        };
        let h = Clipboard::default();
        u.page(6);
        u.focus = 1;
        u.insert("LOG(ü)");
        u.press(&h, "c", 2);
        assert_eq!(h.0.borrow().as_deref(), Some("LOG(ü)"));
        u.press(&h, "left", 0);
        u.press(&h, "left", 1);
        u.press(&h, "c", 2);
        assert_eq!(h.0.borrow().as_deref(), Some("ü"));
        h.0.replace(Some("Hi".into()));
        u.press(&h, "v", 2);
        assert_eq!(u.entries[0].code, "LOG(Hi)");
        u.press(&h, "a", 2);
        h.0.replace(Some("WAIT(1t)\r\nSTOP".into()));
        u.press(&h, "v", 2);
        assert_eq!(u.entries[0].code, "WAIT(1t)\nSTOP");
        u.press(&h, "z", 2);
        assert_eq!(u.entries[0].code, "LOG(Hi)");
        let count = u.undo.len();
        for v in [None, Some(String::new()), Some("a".repeat(8193))] {
            h.0.replace(v);
            u.press(&h, "v", 2);
            assert_eq!(u.entries[0].code, "LOG(Hi)");
            assert_eq!(u.undo.len(), count);
        }
        u.focus = 2;
        u.press(&h, "a", 2);
        h.0.replace(Some("Test".into()));
        u.press(&h, "v", 2);
        assert_eq!(u.entries[0].name, "Test");
        assert!(u.pending.is_empty());
        assert!(!u.vm.running());
    }
}
