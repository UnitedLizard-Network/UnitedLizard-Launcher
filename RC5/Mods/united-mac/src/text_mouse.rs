// Screen-space hit testing for the visible glyphs. Offsets refer to the full
// UTF-8 string, including the lines/columns scrolled out of view.
#[derive(Clone, Default)]
struct TextMouse {
    menu: Option<TextMenu>,
    last_click: Option<TextClick>,
    rows: Vec<TextRow>,
    drag: Option<(usize, usize)>,
    first_line: usize,
    code_window: Option<(usize, usize)>,
    network_start: usize,
    scroll_at: u64,
    now: u64,
    widths: std::collections::BTreeMap<char, f32>,
}
#[derive(Clone)]
struct TextClick {
    field: usize,
    line: usize,
    pos: [f32; 2],
    time: u64,
    count: u8,
}

impl TextClick {
    fn near(&self, pos: [f32; 2]) -> bool {
        (self.pos[0] - pos[0]).abs() <= 4. && (self.pos[1] - pos[1]).abs() <= 4.
    }
}

// Use the character under the pointer, not the nearest insertion point.
// Keep the line separator outside the selection so replacing a line preserves its neighbours.
fn click_span(text: &str, hit: usize, whole_line: bool) -> std::ops::Range<usize> {
    let hit = text.floor_char_boundary(hit);
    let start = text[..hit].rfind('\n').map_or(0, |i| i + 1);
    let end = text[hit..].find('\n').map_or(text.len(), |i| hit + i);
    if whole_line || start == end {
        return start..end;
    }
    let at = if hit == end {
        text.floor_char_boundary(end - 1)
    } else {
        hit
    };
    let class = |c: char| {
        if c.is_alphanumeric() || c == '_' || matches!(c, '\u{300}'..='\u{36f}') {
            1
        } else if c.is_whitespace() {
            2
        } else {
            0
        }
    };
    let ch = text[at..].chars().next().unwrap();
    let kind = class(ch);
    if kind == 0 {
        return at..at + ch.len_utf8();
    }
    let left = text[start..at]
        .char_indices()
        .rev()
        .find(|&(_, c)| class(c) != kind)
        .map_or(start, |(i, c)| start + i + c.len_utf8());
    let right = text[at..end]
        .find(|c| class(c) != kind)
        .map_or(end, |i| at + i);
    left..right
}

#[derive(Clone)]
struct TextRow {
    field: usize,
    y: f32,
    stops: Vec<(f32, usize)>,
}
impl TextMouse {
    fn row(
        &mut self,
        p: &Paint<'_>,
        field: usize,
        x: f32,
        y: f32,
        z: f32,
        start: usize,
        text: &str,
    ) {
        let [mut x, y, _, _] = p.rect([x, y, 0., 0.]);
        let mut stops = vec![(x, start)];
        for (i, c) in text.char_indices() {
            let w = *self
                .widths
                .entry(c)
                .or_insert_with(|| p.d.text_width(c.encode_utf8(&mut [0; 4])));
            x += w * z * p.x.min(p.y);
            stops.push((x, start + i + c.len_utf8()));
        }
        self.rows.push(TextRow { field, y, stops });
    }
    fn nearest_row(&self, field: usize, y: f32) -> Option<&TextRow> {
        self.rows
            .iter()
            .filter(|r| r.field == field)
            .min_by(|a, b| (a.y - y).abs().total_cmp(&(b.y - y).abs()))
    }
    fn offset(&self, field: usize, [x, y]: [f32; 2]) -> Option<usize> {
        let row = self.nearest_row(field, y)?;
        row.stops
            .iter()
            .min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()))
            .map(|v| v.1)
    }
    fn compact(
        &mut self,
        p: &mut Paint<'_>,
        r: Rect,
        field: usize,
        text: &str,
        placeholder: &str,
        bg: u32,
        fg: u32,
        input: Option<&NetworkInput>,
    ) {
        let label = if text.is_empty() { placeholder } else { text };
        let hot = p.use_area(r, if field == 2 { "name" } else { "arg" });
        p.fill(r, if hot { 0xff503e89 } else { bg });
        let [x, y, w, h] = r;
        let width = p.d.text_width(label).max(1.);
        let z = 0.77f32.min((w - 3.) / width);
        let x = x + (w - width * z) / 2.;
        self.row(p, field, x, y + h / 2., z, 0, text);
        if let Some(f) = input {
            let sel = span(text, f.cursor, f.anchor);
            let left = x + p.d.text_width(&text[..sel.start]) * z;
            let size = p.d.text_width(&text[sel.clone()]) * z;
            p.fill(
                [left, y + 2., size.max(0.8), h - 4.],
                if sel.is_empty() { fg } else { 0xff7959d7 },
            );
        }
        p.text(x, y + (h - 8. * z) / 2., label, fg, z);
    }
}
impl Ui {
    fn start_text_drag(&mut self, field: usize, m: [f32; 2], extend: bool) {
        let time = self.text_mouse.now;
        let Some(at) = self.text_mouse.offset(field, m) else {
            return;
        };
        self.text_mouse.drag = None;
        let previous = self.text_mouse.last_click.take();
        if !extend {
            let text = match field {
                1 => &self.entries[self.index].code,
                2 => &self.entries[self.index].name,
                _ => &self.argument,
            };
            let row = self.text_mouse.nearest_row(field, m[1]).unwrap();
            let index = row
                .stops
                .partition_point(|&(x, _)| x <= m[0])
                .saturating_sub(1);
            let hit = row.stops[index].1;
            let line = text[..text.floor_char_boundary(hit)]
                .rfind('\n')
                .map_or(0, |i| i + 1);
            let count = previous
                .filter(|c| {
                    c.field == field
                        && c.line == line
                        && c.near(m)
                        && time.checked_sub(c.time).is_some_and(|dt| dt <= 400)
                })
                .map_or(1, |c| c.count + 1);
            if count < 3 {
                self.text_mouse.last_click = Some(TextClick {
                    field,
                    line,
                    pos: m,
                    time,
                    count,
                });
            }
            if count > 1 {
                let range = click_span(text, hit, count == 3);
                let anchor = (!range.is_empty()).then_some(range.start);
                self.focus = field;
                if field == 1 {
                    self.code_anchor = anchor;
                    self.cursor = range.end;
                } else {
                    self.net_input.anchor = anchor;
                    self.net_input.cursor = range.end;
                }
                return;
            }
        }
        let anchor = if extend && self.focus == field {
            if field == 1 {
                self.code_anchor.unwrap_or(self.cursor)
            } else {
                self.net_input.anchor.unwrap_or(self.net_input.cursor)
            }
        } else {
            at
        };
        self.focus = field;
        self.text_mouse.drag = Some((field, anchor));
        self.text_mouse.scroll_at = self.text_mouse.now + 80;
        self.update_text_drag(m);
    }
    fn update_text_drag(&mut self, m: [f32; 2]) {
        let Some((field, anchor)) = self.text_mouse.drag else {
            return;
        };
        if self
            .text_mouse
            .last_click
            .as_ref()
            .is_some_and(|c| !c.near(m))
        {
            self.text_mouse.last_click = None;
        }
        if self.focus != field {
            self.text_mouse.drag = None;
            return;
        }
        let Some(mut at) = self.text_mouse.offset(field, m) else {
            return;
        };
        // Advance the viewport while dragging past a text field's edge.
        if self.text_mouse.now >= self.text_mouse.scroll_at
            && matches!((self.page, field), (6, 1) | (8, 3))
        {
            let name = if field == 1 { "code" } else { "arg" };
            if let Some(([x, y, w, h], _)) = self.hits.iter().find(|(_, a)| a == name) {
                let text = if field == 1 {
                    &self.entries[self.index].code
                } else {
                    &self.argument
                };
                at = text.floor_char_boundary(at);
                let before = &text[..at];
                let row = before.matches('\n').count();
                let col = before.rsplit('\n').next().unwrap_or("").chars().count();
                if field == 1 && m[1] < *y && row > 0 {
                    at = position(text, row - 1, col);
                } else if field == 1 && m[1] > y + h && text[at..].contains('\n') {
                    at = position(text, row + 1, col);
                } else if m[0] < *x {
                    at = before.char_indices().next_back().map_or(0, |(i, _)| i);
                } else if m[0] > x + w {
                    at += text[at..].chars().next().map_or(0, char::len_utf8);
                }
                self.text_mouse.scroll_at = self.text_mouse.now + 60;
            }
        }
        if field == 1 {
            let code = &self.entries[self.index].code;
            self.cursor = code.floor_char_boundary(at);
            self.code_anchor = (at != anchor).then_some(anchor);
        } else {
            let text = if field == 2 {
                &self.entries[self.index].name
            } else {
                &self.argument
            };
            self.net_input.cursor = text.floor_char_boundary(at);
            self.net_input.anchor = (at != anchor).then_some(anchor);
        }
    }
}
