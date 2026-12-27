const EDIT_ITEMS: [(&str, &str, &str); 4] = [
    ("Ausschneiden", "Strg+X", "x"),
    ("Kopieren", "Strg+C", "c"),
    ("Einfügen", "Strg+V", "v"),
    ("Alles markieren", "Strg+A", "a"),
];

#[derive(Clone)]
struct TextMenu {
    pos: [f32; 2],
    rows: [Rect; 4],
}

impl Ui {
    fn menu_enabled(&self, key: &str) -> bool {
        match key {
            "v" => self.copy_value(false).is_some(),
            "x" => self.copy_value(true).is_some_and(|s| !s.is_empty()),
            _ => self.copy_value(false).is_some_and(|s| !s.is_empty()),
        }
    }

    fn text_menu_click(&mut self, h: &dyn ClientHost, m: [f32; 2], button: i32, hit: &str) -> bool {
        if let Some(menu) = self.text_mouse.menu.take() {
            if button == 0 {
                if let Some(i) = menu.rows.iter().position(|&r| inside(r, m)) {
                    let key = EDIT_ITEMS[i].2;
                    if self.menu_enabled(key) {
                        self.press(h, key, 2);
                    }
                }
                // Outside clicks dismiss the popup without pressing controls below.
                return true;
            }
            if button != 1 || menu.rows.iter().any(|&r| inside(r, m)) {
                return true;
            }
        }
        if button != 1 || self.capture || self.rebind_wheel {
            return false;
        }
        let field = match (self.page, hit) {
            (6, "code") if !self.blocks => 1,
            (6, "name") => 2,
            (8, "arg") => 3,
            (6, "arg") if self.blocks => 3,
            _ => return false,
        };
        self.text_mouse.drag = None;
        self.text_mouse.last_click = None;
        if self.focus != field || !self.menu_enabled("x") {
            let Some(at) = self.text_mouse.offset(field, m) else {
                return true;
            };
            self.focus = field;
            self.code_anchor = None;
            self.net_input.anchor = None;
            if field == 1 {
                self.cursor = self.entries[self.index].code.floor_char_boundary(at);
            } else {
                let text = if field == 2 {
                    &self.entries[self.index].name
                } else {
                    &self.argument
                };
                self.net_input.cursor = text.floor_char_boundary(at);
            }
        }
        self.text_mouse.menu = Some(TextMenu {
            pos: m,
            rows: [[0.; 4]; 4],
        });
        true
    }

    fn draw_text_menu(&mut self, p: &mut Paint<'_>) {
        let Some(menu) = &self.text_mouse.menu else {
            return;
        };
        let x = ((menu.pos[0] - p.origin[0]) / p.x + 1.).clamp(3., 343.);
        let y = ((menu.pos[1] - p.origin[1]) / p.y + 1.).clamp(3., 193.);
        p.fill([x + 2., y + 2., 134., 74.], 0x90050412);
        p.fill([x, y, 134., 74.], 0xff7562b2);
        p.fill([x + 1., y + 1., 132., 72.], 0xff18142e);
        p.fill([x + 6., y + 54., 122., 1.], 0xff3d345c);
        let mut rows = [[0.; 4]; 4];
        for (i, (label, shortcut, key)) in EDIT_ITEMS.into_iter().enumerate() {
            let top = y + 3. + i as f32 * 17. + if i == 3 { 2. } else { 0. };
            let r = [x + 3., top, 128., 17.];
            rows[i] = p.rect(r);
            let enabled = self.menu_enabled(key);
            let hot = enabled && inside(rows[i], p.mouse);
            if hot {
                p.fill(r, 0xff503e89);
                p.fill([x + 3., top, 1.5, 17.], 0xffb79bff);
            }
            let color = if enabled { 0xfff3efff } else { 0xff827b98 };
            let z = 0.84f32.min(80. / p.d.text_width(label).max(1.));
            p.text(x + 8., top + 8.5 - 4. * z, label, color, z);
            p.label(
                [x + 89., top, 40., 17.],
                shortcut,
                0.72,
                if enabled { 0xffc7b6ff } else { color },
            );
        }
        if let Some(menu) = &mut self.text_mouse.menu {
            menu.rows = rows;
        }
    }
}
