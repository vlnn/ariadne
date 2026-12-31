use crate::drag::{self, Grip, Wish};
use crate::layout::{self, InView, LaneView, Scale, Show, Span, State, Timeline};
use crate::model::{self, Data, Item, Kind, Status, What};
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, Timelike, Weekday};
use layout::midnight;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Rect, Rounding, Sense, Stroke, Ui};
use ariadne::store::Store;
use ariadne::view::Query;
use ariadne::{session, timeline};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

const LABEL_W: f32 = 132.0;
const HEAD_H: f32 = 44.0;
const ROW_H: f32 = 26.0;
const BAR_H: f32 = 19.0;
const STRIP_H: f32 = 22.0;
const LANE_MIN_H: f32 = 48.0;
const BLOCKS_FROM_PX: f32 = 200.0;
const LANE_PAD: f32 = 8.0;
const SEEN_H: f32 = 24.0;
const LIGHT: [(u8, u8, u8); 7] = [(47, 109, 181), (46, 133, 96), (138, 74, 158), (22, 128, 138), (168, 90, 42), (90, 107, 133), (115, 128, 58)];
const DARK: [(u8, u8, u8); 7] = [(106, 165, 234), (92, 192, 149), (192, 132, 214), (76, 192, 203), (224, 147, 92), (154, 171, 198), (179, 192, 106)];

struct Drag {
    span: usize,
    grip: Grip,
    from: egui::Pos2,
}

pub struct App {
    folder: PathBuf,
    store: Option<Store>,
    drag: Option<Drag>,
    notice: String,
    data: Data,
    timeline: Timeline,
    error: Option<String>,
    now: NaiveDateTime,
    scale: Scale,
    left: f64,
    px: f32,
    fit: bool,
    scroll: f32,
    show: Show,
    selected: Option<String>,
    search: String,
    stamp: Vec<Option<SystemTime>>,
    checked: Instant,
    held: Option<(NaiveDateTime, NaiveDateTime)>,
    window: Option<(NaiveDateTime, NaiveDateTime)>,
    moved: Instant,
    seen: Vec<ariadne::observed::Stretch>,
    seen_for: Option<(NaiveDate, NaiveDate)>,
}

struct Theme {
    text: Color32,
    strong: Color32,
    weak: Color32,
    line: Color32,
    band: Color32,
    back: Color32,
    accent: Color32,
    late: Color32,
    dark: bool,
}

impl Theme {
    fn of(ui: &Ui) -> Theme {
        let visuals = ui.visuals();
        Theme {
            text: visuals.text_color(),
            strong: visuals.strong_text_color(),
            weak: visuals.weak_text_color(),
            line: visuals.widgets.noninteractive.bg_stroke.color,
            band: visuals.faint_bg_color,
            back: visuals.panel_fill,
            accent: if visuals.dark_mode { Color32::from_rgb(224, 169, 58) } else { Color32::from_rgb(184, 128, 28) },
            late: if visuals.dark_mode { Color32::from_rgb(240, 112, 95) } else { Color32::from_rgb(194, 59, 46) },
            dark: visuals.dark_mode,
        }
    }

    fn lane(&self, index: usize) -> Color32 {
        let (r, g, b) = if self.dark { DARK[index % 7] } else { LIGHT[index % 7] };
        Color32::from_rgb(r, g, b)
    }
}

#[derive(Debug, Clone, Copy)]
enum Hit {
    Span(usize),
    Block(usize),
    Reminder(usize),
    Seen(usize),
}

struct View {
    body: Rect,
    left: f64,
    px: f32,
    origin: NaiveDate,
}

impl View {
    fn x(&self, days: f64) -> f32 {
        self.body.left() + ((days - self.left) * self.px as f64) as f32
    }

    fn day(&self, date: NaiveDate) -> f64 {
        (date - self.origin).num_days() as f64
    }

    fn starts(&self, date: NaiveDate) -> f32 {
        self.x(self.day(date))
    }

    fn date(&self, days: f64) -> NaiveDate {
        self.origin + Duration::days(days.floor() as i64)
    }

    fn at(&self, moment: NaiveDateTime) -> f32 {
        self.x(self.day(moment.date()) + moment.num_seconds_from_midnight() as f64 / 86400.0)
    }

    fn moment(&self, days: f64) -> NaiveDateTime {
        midnight(self.origin) + Duration::seconds((days * 86400.0).round() as i64)
    }

    fn days_wide(&self) -> f64 {
        (self.body.width() / self.px) as f64
    }

    fn window(&self) -> (NaiveDateTime, NaiveDateTime) {
        (self.moment(self.left), self.moment(self.left + self.days_wide()))
    }

    fn visible(&self) -> (NaiveDate, NaiveDate) {
        (self.date(self.left) - Duration::days(1), self.date(self.left + self.days_wide()) + Duration::days(1))
    }
}

fn clock_now() -> NaiveDateTime {
    std::env::var("ARIADNE_NOW")
        .ok()
        .and_then(|text| NaiveDateTime::parse_from_str(&text, "%Y-%m-%dT%H:%M").ok())
        .unwrap_or_else(|| Local::now().naive_local())
}

fn hours(minutes: u32) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

fn short(date: NaiveDate) -> String {
    date.format("%-d %b %Y").to_string()
}

fn alpha(color: Color32, share: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (255.0 * share) as u8)
}

impl App {
    pub fn new(search: String, scale: Scale) -> App {
        let mut app = App {
            folder: PathBuf::new(),
            store: None,
            drag: None,
            notice: String::new(),
            data: Data::default(),
            timeline: Timeline::default(),
            error: None,
            now: clock_now(),
            scale,
            left: 0.0,
            px: 30.0,
            fit: true,
            scroll: 0.0,
            show: Show { done: true, undated: false },
            selected: None,
            search,
            stamp: Vec::new(),
            checked: Instant::now(),
            held: None,
            window: None,
            moved: Instant::now(),
            seen: Vec::new(),
            seen_for: None,
        };
        app.reload();
        app.go_to(scale.start(app.now));
        app
    }

    fn files_stamp(&self) -> Vec<Option<SystemTime>> {
        ["items.edn", "journal.edn", "reminders.edn"].iter().map(|name| std::fs::metadata(self.folder.join(name)).and_then(|meta| meta.modified()).ok()).collect()
    }

    fn reload(&mut self) {
        let origin = self.now.date();
        self.now = clock_now();
        self.left -= (self.now.date() - origin).num_days() as f64;
        match session::opened() {
            Ok(store) => {
                self.folder = store.dir.clone();
                self.store = Some(store);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
        self.stamp = self.files_stamp();
        self.seen_for = None;
        self.rebuild();
    }

    fn hue(&self, lane: usize) -> usize {
        lane - self.timeline.lanes.iter().take_while(|lane| lane.reminders).count().min(lane)
    }

    fn rebuild(&mut self) {
        if let Some(store) = &self.store {
            self.data = model::of(store, &Query::parse(&self.search).within(&store.items));
        }
        self.timeline = layout::build(&self.data, self.now.date(), self.show);
    }

    fn refresh_if_changed(&mut self) {
        if self.checked.elapsed().as_millis() < 1000 {
            return;
        }
        self.checked = Instant::now();
        let now = clock_now();
        if self.files_stamp() != self.stamp || (now.hour(), now.minute()) != (self.now.hour(), self.now.minute()) {
            self.reload();
        }
    }

    fn left_moment(&self) -> NaiveDateTime {
        midnight(self.now.date()) + Duration::seconds((self.left * 86400.0).round() as i64 + 30)
    }

    fn period(&self) -> NaiveDateTime {
        self.scale.start(self.left_moment())
    }

    fn anchor(&self) -> NaiveDateTime {
        match self.window {
            Some((from, to)) if self.now >= from && self.now < to => self.now,
            _ => self.left_moment(),
        }
    }

    fn title(&self, period: NaiveDateTime) -> String {
        let near = |a: NaiveDateTime, b: NaiveDateTime| (a - b).num_seconds().abs() <= 90;
        match self.window {
            Some((from, to)) if !(near(from, period) && near(to, self.scale.next(period))) => {
                let last = to - Duration::minutes(1);
                if from.date() == last.date() {
                    format!("{} · {}–{}", from.format("%a %-d %b %Y"), from.format("%H:%M"), to.format("%H:%M"))
                } else {
                    format!("{} – {}", from.format("%-d %b"), last.format("%-d %b %Y"))
                }
            }
            _ => self.scale.title(period),
        }
    }

    fn go_to(&mut self, start: NaiveDateTime) {
        self.left = (start - midnight(self.now.date())).num_seconds() as f64 / 86400.0;
        self.fit = true;
        self.held = None;
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let period = self.period();
            if ui.button("‹").on_hover_text("Earlier").clicked() {
                self.go_to(self.scale.previous(period));
            }
            if ui.button("Today").clicked() {
                self.go_to(self.scale.start(self.now));
            }
            if ui.button("›").on_hover_text("Later").clicked() {
                self.go_to(self.scale.next(period));
            }
            ui.strong(self.title(period));
            ui.separator();
            for scale in Scale::ALL {
                if ui.selectable_label(self.scale == scale, scale.name()).clicked() {
                    let anchor = self.anchor();
                    self.scale = scale;
                    self.go_to(scale.start(anchor));
                }
            }
            ui.separator();
            let done = if self.show.done { "Done and dropped".to_string() } else { format!("Done and dropped ({} hidden)", self.timeline.hidden_done) };
            let undated = if self.show.undated { "Undated, not started".to_string() } else { format!("Undated, not started ({} hidden)", self.timeline.hidden_undated) };
            if ui.checkbox(&mut self.show.done, done).changed() | ui.checkbox(&mut self.show.undated, undated).changed() {
                self.rebuild();
            }
            ui.separator();
            if ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Filter: words, #area, ^project, !idea").desired_width(220.0)).changed() {
                self.rebuild();
            }
            ui.separator();
            ui.weak(format!("{} · as of {}", self.folder.display(), self.now.format("%-d %b %H:%M")));
        });
        if !self.notice.is_empty() {
            ui.weak(&self.notice);
        }
        if let Some(error) = &self.error {
            ui.colored_label(Theme::of(ui).late, format!("Could not read the data, showing the last good copy. {error}"));
        }
    }

    fn details(&mut self, ui: &mut Ui) {
        let Some(item) = self.selected.as_ref().and_then(|id| self.data.items.iter().find(|item| &item.id == id)) else { return };
        let kind = match item.kind {
            Kind::Task => "task",
            Kind::Idea => "idea",
            Kind::Project => "project",
        };
        let status = match item.status {
            Status::Open => "open",
            Status::Done => "done",
            Status::Dropped => "dropped",
        };
        let running = if self.data.running.as_deref() == Some(item.id.as_str()) { " · clock running" } else { "" };
        ui.weak(format!("{kind} · {status}{running}"));
        ui.heading(&item.text);
        ui.add_space(6.0);
        let project = item.project.as_ref().and_then(|id| self.data.items.iter().find(|other| &other.id == id)).map(|other| other.text.clone());
        let areas = if item.areas.is_empty() { "#inbox".to_string() } else { item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ") };
        let overdue = item.status == Status::Open && item.due.is_some_and(|due| due < self.now.date());
        let rows = [
            ("Areas", Some(areas)),
            ("Project", project),
            ("Created", item.created.map(short)),
            ("Due", item.due.map(|due| if overdue { format!("{} · overdue", short(due)) } else { short(due) })),
            ("Done", item.done.map(short)),
            ("Picked for", item.picked.map(short)),
            ("First worked", item.first_worked.map(short)),
            ("Time logged", (item.minutes > 0).then(|| hours(item.minutes))),
        ];
        egui::Grid::new("details").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
            for (name, value) in rows {
                if let Some(value) = value {
                    ui.weak(name);
                    ui.label(value);
                    ui.end_row();
                }
            }
        });
        if let Some(note) = &item.note {
            ui.separator();
            ui.label(note);
        }
        ui.add_space(8.0);
        if ui.button("Close").clicked() {
            self.selected = None;
        }
    }

    fn settled_window(&mut self, ui: &Ui, window: (NaiveDateTime, NaiveDateTime), moving: bool) -> (NaiveDateTime, NaiveDateTime) {
        const SETTLE_MS: u64 = 350;
        if moving {
            self.moved = Instant::now();
        }
        let waited = self.moved.elapsed().as_millis() as u64;
        let held = match self.held {
            Some((from, to)) if waited < SETTLE_MS => {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(SETTLE_MS - waited + 10));
                (from.min(window.0), to.max(window.1))
            }
            _ => window,
        };
        self.held = Some(held);
        held
    }

    fn lane_tops(views: &[LaneView]) -> Vec<f32> {
        let mut top = 0.0;
        let mut tops = Vec::with_capacity(views.len() + 1);
        for view in views {
            tops.push(top);
            if view.shown {
                top += (STRIP_H + view.height as f32 * ROW_H + LANE_PAD).max(LANE_MIN_H);
            }
        }
        tops.push(top);
        tops
    }

    fn handle_input(&mut self, ui: &Ui, response: &egui::Response, body: Rect) {
        if self.fit {
            self.px = (body.width() / self.scale.days(self.period()) as f32).max(0.2);
            self.fit = false;
        }
        // the frame a drag starts on does not pan: what was pressed is still to be found, where it was drawn
        if response.dragged() && self.drag.is_none() && !response.drag_started() {
            self.left -= (response.drag_delta().x / self.px) as f64;
            self.scroll -= response.drag_delta().y;
        }
        if let Some(pointer) = response.hover_pos() {
            let (scrolled, zoom) = ui.input(|input| (input.smooth_scroll_delta, input.zoom_delta()));
            if zoom != 1.0 {
                let offset = (pointer.x - body.left()).max(0.0);
                let under = self.left + (offset / self.px) as f64;
                self.px = (self.px * zoom).clamp(0.4, 2_000_000.0);
                self.left = under - (offset / self.px) as f64;
                self.scale = match body.width() / self.px {
                    days if days <= 0.2 => Scale::Hour,
                    days if days <= 2.5 => Scale::Day,
                    days if days <= 16.0 => Scale::Week,
                    days if days <= 100.0 => Scale::Month,
                    _ => Scale::Year,
                };
            }
            self.left -= (scrolled.x / self.px) as f64;
            self.scroll -= scrolled.y;
        }
    }

    fn timeline(&mut self, ui: &mut Ui) {
        let theme = Theme::of(ui);
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let strip = self.seen_strip_height(rect.width() - LABEL_W);
        let body = Rect::from_min_max(pos2(rect.left() + LABEL_W, rect.top() + HEAD_H + strip), rect.max);
        let before = (self.left, self.px);
        self.handle_input(ui, &response, body);
        let view = View { body, left: self.left, px: self.px, origin: self.now.date() };
        self.see(&view, strip);
        self.window = Some(view.window());
        let with_spans = view.days_wide() >= 0.999;
        let window = self.settled_window(ui, view.window(), before != (self.left, self.px));
        let in_view = layout::in_window(&self.timeline, &self.data, window.0, window.1, with_spans);
        let lanes = in_view.lanes.as_slice();
        let tops = Self::lane_tops(lanes);
        self.scroll = self.scroll.clamp(0.0, (tops.last().unwrap_or(&0.0) - body.height()).max(0.0));
        let painter = ui.painter_at(rect);
        let inside = painter.with_clip_rect(body);
        let lane_y = |lane: usize| body.top() + tops[lane] - self.scroll;

        for (index, _) in lanes.iter().enumerate().filter(|(_, lane)| lane.shown).step_by(2) {
            inside.rect_filled(Rect::from_min_max(pos2(body.left(), lane_y(index)), pos2(body.right(), lane_y(index + 1))), Rounding::ZERO, theme.band);
        }
        let labels = grid(&inside, &view, &theme);
        let mut hits = self.clock(&inside, &view, &theme, lanes, &lane_y);
        hits.extend(self.bars(&inside, &view, &theme, &in_view, &lane_y));
        hits.extend(self.reminders(&inside, &view, &theme, lanes, &lane_y));
        let now_x = view.x(self.now.num_seconds_from_midnight() as f64 / 86400.0);
        inside.line_segment([pos2(now_x, body.top()), pos2(now_x, body.bottom())], Stroke::new(1.5_f32, theme.accent));

        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), body.top())), Rounding::ZERO, theme.back);
        let head = painter.with_clip_rect(Rect::from_min_max(pos2(body.left(), rect.top()), pos2(rect.right(), body.top())));
        for (x, text, major) in labels {
            head.text(pos2(x, rect.top() + if major { 12.0 } else { 32.0 }), Align2::LEFT_CENTER, text, FontId::proportional(if major { 13.0 } else { 11.0 }), if major { theme.text } else { theme.weak });
        }
        head.add(egui::Shape::convex_polygon(vec![pos2(now_x - 5.0, body.top() - 7.0), pos2(now_x + 5.0, body.top() - 7.0), pos2(now_x, body.top())], theme.accent, Stroke::NONE));
        hits.extend(self.seen_strip(&painter, rect, &view, &theme, strip));
        self.lane_labels(&painter, rect, body, &theme, lanes, &lane_y);
        if lanes.iter().all(|lane| !lane.shown) {
            painter.text(body.center(), Align2::CENTER_CENTER, "Nothing in this period", FontId::proportional(14.0), theme.weak);
        }

        let pointer = response.hover_pos().filter(|at| at.x >= body.left() && at.y >= body.top() - strip);
        let under = pointer.and_then(|at| hits.iter().rev().find(|(area, _)| area.contains(at)).map(|(_, hit)| *hit));
        let lane_at = |y: f32| (0..lanes.len()).find(|lane| lanes[*lane].shown && !self.timeline.lanes[*lane].reminders && y >= lane_y(*lane) && y < lane_y(*lane + 1));
        let gripped = |at: egui::Pos2| hits.iter().rev().find(|(area, _)| area.contains(at)).and_then(|(_, hit)| self.grip_of(*hit, at, &view, with_spans));
        if let Some((_, grip)) = pointer.filter(|_| self.drag.is_none()).and_then(gripped) {
            ui.ctx().set_cursor_icon(if grip == Grip::Body { egui::CursorIcon::Grab } else { egui::CursorIcon::ResizeHorizontal });
        }
        if response.drag_started() {
            let pressed = ui.input(|input| input.pointer.press_origin());
            self.drag = pressed.filter(|at| body.contains(*at)).and_then(|at| gripped(at).map(|(span, grip)| Drag { span, grip, from: at }));
        }
        let wish = self.drag.as_ref().zip(ui.input(|input| input.pointer.latest_pos())).and_then(|(drag, at)| self.wish_of(drag, at, &view, lane_at(at.y)).map(|wish| (wish, at)));
        if let Some((wish, at)) = &wish {
            self.preview(&inside, &view, &theme, wish, *at, lane_at(at.y).map(|lane| Rect::from_min_max(pos2(body.left(), lane_y(lane)), pos2(body.right(), lane_y(lane + 1)))));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if response.drag_stopped() {
            if let Some((wish, _)) = wish {
                self.grant(wish);
            }
            self.drag = None;
        }
        if response.clicked() {
            let picked = under.and_then(|hit| self.item_of(hit)).map(|item| self.data.items[item].id.clone());
            self.selected = if picked == self.selected { None } else { picked };
        }
        if let Some(hit) = under {
            response.on_hover_text_at_pointer(self.describe(hit));
        }
    }

    fn core_item(&self, span: usize) -> Option<&ariadne::item::Item> {
        let id = &self.data.items[self.timeline.spans.get(span)?.item].id;
        self.store.as_ref()?.items.iter().find(|item| &item.id == id)
    }

    // only an open item's bar is moved, and only while whole days are on screen
    fn grip_of(&self, hit: Hit, at: egui::Pos2, view: &View, whole_days: bool) -> Option<(usize, Grip)> {
        let Hit::Span(index) = hit else { return None };
        let item = self.core_item(index).filter(|item| item.is_open() && whole_days)?;
        let span = &self.timeline.spans[index];
        let right = item.due.map_or(view.starts(span.to), |due| view.starts(due)) + view.px - 1.0;
        drag::grip_at(at.x, view.starts(span.from) + 1.0, right).map(|grip| (index, grip))
    }

    fn wish_of(&self, drag: &Drag, at: egui::Pos2, view: &View, lane: Option<usize>) -> Option<Wish> {
        let item = self.core_item(drag.span)?;
        let from = self.timeline.spans[drag.span].lane;
        match lane.filter(|lane| *lane != from && drag.grip == Grip::Body) {
            Some(to) => Some(Wish::Area(drag::retag(item, &self.timeline.lanes[from].name, &self.timeline.lanes[to].name))),
            None => {
                let by = ((at.x - drag.from.x) / view.px).round() as i64;
                let under = view.date(view.left + ((at.x - view.body.left()) / view.px) as f64);
                Some(Wish::Days(drag::days(item, drag.grip, by, under))).filter(|wish| matches!(wish, Wish::Days(days) if drag::changes(item, days)))
            }
        }
    }

    fn preview(&self, painter: &Painter, view: &View, theme: &Theme, wish: &Wish, at: egui::Pos2, lane: Option<Rect>) {
        let Some(item) = self.drag.as_ref().and_then(|drag| self.core_item(drag.span)) else { return };
        let outline = Stroke::new(1.5_f32, theme.accent);
        match (wish, lane) {
            (Wish::Area(_), Some(lane)) => {
                painter.rect_filled(lane, Rounding::ZERO, alpha(theme.accent, 0.07));
            }
            (Wish::Days(days), _) => {
                let (start, due) = (days.start.unwrap_or(item.begins()), days.due.or(item.due).unwrap_or(self.now.date()));
                let y = (at.y - BAR_H / 2.0).max(view.body.top());
                painter.rect_stroke(Rect::from_min_max(pos2(view.starts(start), y), pos2(view.starts(due.max(start)) + view.px, y + BAR_H)), Rounding::same(4.0), outline);
            }
            _ => {}
        }
        let label = painter.layout_no_wrap(drag::told(item, wish), FontId::proportional(11.5), Color32::BLACK);
        let corner = pos2((at.x + 12.0).min(view.body.right() - label.size().x - 12.0), at.y - 28.0);
        painter.rect_filled(Rect::from_min_size(corner, label.size() + vec2(12.0, 6.0)), Rounding::same(4.0), theme.accent);
        painter.galley(corner + vec2(6.0, 3.0), label, Color32::BLACK);
    }

    // the file is read again first, so a change the panel made in the meantime is not written over
    fn grant(&mut self, wish: Wish) {
        let granted = session::opened().and_then(|mut store| {
            let told = match &wish {
                Wish::Days(days) => timeline::apply(&mut store.items, days),
                Wish::Area(retag) => timeline::retag(&mut store.items, retag),
            }?;
            store.save().map(|_| told)
        });
        self.notice = granted.unwrap_or_else(|problem| problem);
        self.reload();
    }

    fn item_of(&self, hit: Hit) -> Option<usize> {
        match hit {
            Hit::Span(span) => Some(self.timeline.spans[span].item),
            Hit::Block(block) => match self.data.blocks[block].what {
                What::Item(item) => Some(item),
                What::Line(_) => None,
            },
            Hit::Reminder(_) | Hit::Seen(_) => None,
        }
    }

    fn block_text(&self, block: usize) -> &str {
        match &self.data.blocks[block].what {
            What::Item(item) => &self.data.items[*item].text,
            What::Line(line) => line,
        }
    }

    fn describe(&self, hit: Hit) -> String {
        match hit {
            Hit::Span(span) => {
                let span = &self.timeline.spans[span];
                let item = &self.data.items[span.item];
                let time = if item.minutes > 0 { format!("\n{} logged", hours(item.minutes)) } else { String::new() };
                let due = item.due.map(|due| format!("\ndue {}", short(due))).unwrap_or_default();
                format!("{}\n{} – {}{due}{time}", item.text, short(span.from), short(span.to))
            }
            Hit::Block(index) => {
                let block = &self.data.blocks[index];
                format!("{}\nclock: {} – {} · {}", self.block_text(index), block.start.format("%-d %b %H:%M"), block.end.format("%H:%M"), hours(block.minutes()))
            }
            Hit::Reminder(index) => {
                let reminder = &self.data.reminders[index];
                format!("{}\nreminder at {}", reminder.text, reminder.at.format("%-d %b %H:%M"))
            }
            Hit::Seen(index) => self.seen[index].told(),
        }
    }

    fn clock(&self, painter: &Painter, view: &View, theme: &Theme, lanes: &[LaneView], lane_y: &dyn Fn(usize) -> f32) -> Vec<(Rect, Hit)> {
        if view.px < BLOCKS_FROM_PX {
            self.worked_strips(painter, view, theme, lanes, lane_y);
            return Vec::new();
        }
        let (from, to) = view.window();
        let first = self.data.blocks.partition_point(|block| block.end <= from);
        let mut hits = Vec::new();
        for (index, block) in self.data.blocks.iter().enumerate().skip(first).take_while(|(_, block)| block.start < to).filter(|(index, _)| !self.timeline.on_bar[*index]) {
            for lane in self.timeline.block_lanes[index].iter().copied().filter(|lane| lanes[*lane].shown) {
                let (x0, x1) = (view.at(block.start), view.at(block.end).max(view.at(block.start) + 1.5));
                let area = Rect::from_min_max(pos2(x0 + 0.5, lane_y(lane) + 3.0), pos2(x1 - 0.5, lane_y(lane) + STRIP_H - 2.0));
                painter.rect_filled(area, Rounding::same(3.0f32.min(area.width() / 2.0)), alpha(theme.lane(self.hue(lane)), 0.55));
                let text_x = (x0 + 5.0).max(view.body.left() + 5.0);
                if x1 - text_x > 34.0 {
                    painter.with_clip_rect(area.intersect(view.body)).text(pos2(text_x, area.center().y), Align2::LEFT_CENTER, self.block_text(index), FontId::proportional(11.5), theme.strong);
                }
                hits.push((area, Hit::Block(index)));
            }
        }
        hits
    }

    fn reminders(&self, painter: &Painter, view: &View, theme: &Theme, lanes: &[LaneView], lane_y: &dyn Fn(usize) -> f32) -> Vec<(Rect, Hit)> {
        let Some(lane) = self.timeline.lanes.iter().position(|lane| lane.reminders).filter(|lane| lanes[*lane].shown) else { return Vec::new() };
        let (from, to) = view.window();
        let y = lane_y(lane) + LANE_MIN_H / 2.0;
        let mut shown: Vec<(usize, f32)> = self.data.reminders.iter().enumerate().filter(|(_, reminder)| reminder.at >= from && reminder.at < to).map(|(index, reminder)| (index, view.at(reminder.at))).collect();
        shown.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut hits = Vec::new();
        for (place, (index, x)) in shown.iter().enumerate() {
            let room = shown.get(place + 1).map_or(view.body.right(), |next| next.1 - 10.0);
            painter.add(egui::Shape::convex_polygon(vec![pos2(*x, y - 6.0), pos2(x + 6.0, y), pos2(*x, y + 6.0), pos2(x - 6.0, y)], theme.accent, Stroke::NONE));
            let reminder = &self.data.reminders[*index];
            let label = if view.px >= BLOCKS_FROM_PX { format!("{} {}", reminder.at.format("%H:%M"), reminder.text) } else { reminder.text.clone() };
            if room - x > 40.0 {
                painter.with_clip_rect(Rect::from_min_max(pos2(x + 10.0, y - 10.0), pos2(room, y + 10.0)).intersect(view.body)).text(pos2(x + 10.0, y), Align2::LEFT_CENTER, label, FontId::proportional(12.0), theme.text);
            }
            hits.push((Rect::from_center_size(pos2(*x, y), vec2(16.0, 16.0)), Hit::Reminder(*index)));
        }
        hits
    }

    // what daybook saw is drawn only where blocks are, under the header and over every lane
    fn seen_strip_height(&self, width: f32) -> f32 {
        let known = self.store.as_ref().is_some_and(|store| store.seen.is_known());
        let fitted = if self.fit { width / self.scale.days(self.period()) as f32 } else { self.px };
        if known && fitted >= BLOCKS_FROM_PX { SEEN_H } else { 0.0 }
    }

    fn see(&mut self, view: &View, strip: f32) {
        let days = view.visible();
        if strip == 0.0 || self.seen_for == Some(days) {
            return;
        }
        self.seen_for = Some(days);
        let until = midnight(days.1 + Duration::days(1)).min(self.now);
        self.seen = self.store.as_ref().map_or_else(Vec::new, |store| store.seen.between(midnight(days.0), until));
    }

    fn seen_strip(&self, painter: &Painter, rect: Rect, view: &View, theme: &Theme, strip: f32) -> Vec<(Rect, Hit)> {
        if strip == 0.0 {
            return Vec::new();
        }
        let body = view.body;
        let (top, bottom) = (body.top() - strip, body.top());
        painter.text(pos2(rect.left() + 10.0, (top + bottom) / 2.0), Align2::LEFT_CENTER, "observed", FontId::proportional(11.0), theme.weak);
        painter.line_segment([pos2(rect.left(), bottom), pos2(rect.right(), bottom)], Stroke::new(1.0_f32, theme.line));
        let across = Rect::from_min_max(pos2(body.left(), top), pos2(body.right(), bottom));
        let inside = painter.with_clip_rect(across);
        let mut hits = Vec::new();
        for (index, stretch) in self.seen.iter().enumerate().filter(|(_, stretch)| !stretch.away) {
            let (x0, x1) = (view.at(stretch.start), view.at(stretch.end).max(view.at(stretch.start) + 1.5));
            if x1 < body.left() || x0 > body.right() {
                continue;
            }
            let area = Rect::from_min_max(pos2(x0 + 0.5, top + 3.0), pos2(x1 - 0.5, bottom - 3.0));
            inside.rect_filled(area, Rounding::same(3.0f32.min(area.width() / 2.0)), alpha(theme.text, 0.22));
            let text_x = (x0 + 5.0).max(body.left() + 5.0);
            if x1 - text_x > 34.0 {
                inside.with_clip_rect(area).text(pos2(text_x, area.center().y), Align2::LEFT_CENTER, &stretch.name, FontId::proportional(11.0), theme.strong);
            }
            hits.push((area, Hit::Seen(index)));
        }
        hits
    }

    fn worked_strips(&self, painter: &Painter, view: &View, theme: &Theme, lanes: &[LaneView], lane_y: &dyn Fn(usize) -> f32) {
        let (first, last) = view.visible();
        let busiest = self.data.worked.values().flat_map(|days| days.values()).copied().max().unwrap_or(1).max(1) as f32;
        for (index, lane) in self.timeline.lanes.iter().enumerate().filter(|(index, _)| lanes[*index].shown) {
            let Some(days) = self.data.worked.get(&lane.name) else { continue };
            let base = lane_y(index) + STRIP_H - 3.0;
            for (day, minutes) in days.range(first..=last) {
                let wide = view.px >= 45.0;
                let tall = 2.0 + if wide { 4.0 } else { 15.0 } * *minutes as f32 / busiest;
                let x = view.starts(*day);
                painter.rect_filled(Rect::from_min_max(pos2(x + 0.5, base - tall), pos2(x + (view.px - 1.0).max(1.0), base)), Rounding::same(1.0), alpha(theme.lane(self.hue(index)), if wide { 0.45 } else { 0.75 }));
                if wide {
                    painter.text(pos2(x + 5.0, base - 12.0), Align2::LEFT_CENTER, format!("{} logged", hours(*minutes)), FontId::proportional(10.5), theme.strong);
                }
            }
        }
    }

    fn bars(&self, painter: &Painter, view: &View, theme: &Theme, in_view: &InView, lane_y: &dyn Fn(usize) -> f32) -> Vec<(Rect, Hit)> {
        let today = self.now.date();
        let lanes = &in_view.lanes;
        let mut hits = Vec::new();
        for (index, span) in self.timeline.spans.iter().enumerate().filter(|(_, span)| in_view.draws(span)) {
            let Some(row) = lanes[span.lane].rows[span.row] else { continue };
            let (x0, x1) = (view.starts(span.from) + 1.0, (view.starts(span.to) + view.px - 1.0).max(view.starts(span.from) + 4.0));
            let y = lane_y(span.lane) + STRIP_H + row as f32 * ROW_H + (ROW_H - BAR_H) / 2.0;
            let room = span.room_until.map_or(view.body.right(), |next| view.starts(next) - 6.0).max(x1);
            if room < view.body.left() || x0 > view.body.right() || y + BAR_H < view.body.top() || y > view.body.bottom() {
                continue;
            }
            let item = &self.data.items[span.item];
            let fade = 1.0;
            let color = theme.lane(self.hue(span.lane));
            let bar = Rect::from_min_max(pos2(x0, y), pos2(x1, y + BAR_H));
            let (fill, edge) = match span.state {
                State::Open | State::Overdue => (0.22, 1.0),
                State::Undated => (0.10, 0.45),
                State::Done => (0.13, 0.35),
                State::Dropped => (0.05, 0.25),
            };
            let round = Rounding::same(4.0f32.min(bar.width() / 2.0));
            painter.rect_filled(bar, round, alpha(color, fill * fade));
            painter.rect_stroke(bar, round, Stroke::new(1.0_f32, alpha(color, edge * fade)));
            let tracked = self.tracked(painter, view, span.item, bar, color, fade);
            self.due_mark(painter, view, theme, span, item, bar, fade);
            if self.selected.as_deref() == Some(item.id.as_str()) {
                painter.rect_stroke(bar.expand(1.5), round, Stroke::new(2.0_f32, theme.accent));
            }
            let text_x = (x0 + 6.0).max(view.body.left() + 6.0).min((x1 - 30.0).max(x0 + 6.0));
            if room - text_x > 28.0 {
                let mark = if self.data.running.as_deref() == Some(item.id.as_str()) { "▶ " } else if item.status == Status::Open && item.picked.is_some_and(|day| day <= today) { "• " } else { "" };
                let ink = if span.state == State::Dropped { theme.weak } else { theme.strong };
                let font = FontId::proportional(if item.kind == Kind::Project { 13.0 } else { 12.5 });
                let clipped = painter.with_clip_rect(Rect::from_min_max(pos2(text_x, y - 2.0), pos2(room, y + BAR_H + 2.0)).intersect(view.body));
                let written = clipped.text(pos2(text_x, y + BAR_H / 2.0), Align2::LEFT_CENTER, format!("{mark}{}", item.text), font, alpha(ink, fade));
                if matches!(span.state, State::Done | State::Dropped) {
                    clipped.line_segment([pos2(written.left(), written.center().y + 1.0), pos2(written.right(), written.center().y + 1.0)], Stroke::new(1.0_f32, alpha(ink, 0.8 * fade)));
                }
            }
            hits.push((Rect::from_min_max(pos2(x0, y), pos2(x1.max(x0 + 60.0).min(room), y + BAR_H)), Hit::Span(index)));
            hits.extend(tracked);
        }
        hits
    }

    fn tracked(&self, painter: &Painter, view: &View, item: usize, bar: Rect, color: Color32, fade: f32) -> Vec<(Rect, Hit)> {
        let inside = painter.with_clip_rect(bar.intersect(view.body));
        if view.px < BLOCKS_FROM_PX {
            let (first, last) = view.visible();
            for (day, minutes) in self.data.items[item].days.range(first..=last) {
                let x = view.starts(*day);
                let strength = 0.40 + 0.35 * (*minutes as f32 / 240.0).min(1.0);
                inside.rect_filled(Rect::from_min_max(pos2(x, bar.top()), pos2(x + view.px.max(1.5), bar.bottom())), Rounding::ZERO, alpha(color, strength * fade));
            }
            return Vec::new();
        }
        let (from, to) = view.window();
        let mine = &self.data.item_blocks[item];
        let first = mine.partition_point(|block| self.data.blocks[*block].end <= from);
        let mut hits = Vec::new();
        for index in mine[first..].iter().copied().take_while(|block| self.data.blocks[*block].start < to) {
            let block = &self.data.blocks[index];
            let area = Rect::from_min_max(pos2(view.at(block.start), bar.top()), pos2(view.at(block.end).max(view.at(block.start) + 1.5), bar.bottom()));
            inside.rect_filled(area, Rounding::same(2.0), alpha(color, 0.8 * fade));
            hits.push((area.intersect(bar), Hit::Block(index)));
        }
        hits
    }

    fn due_mark(&self, painter: &Painter, view: &View, theme: &Theme, span: &Span, item: &Item, bar: Rect, fade: f32) {
        let Some(due) = item.due.filter(|_| item.status == Status::Open) else { return };
        let x = view.starts(due) + view.px;
        if span.state == State::Overdue {
            let late = Rect::from_min_max(pos2(x.max(bar.left()), bar.top()), bar.max);
            painter.rect_filled(late, Rounding::same(2.0), alpha(theme.late, 0.35 * fade));
            painter.rect_stroke(late, Rounding::same(2.0), Stroke::new(1.0_f32, alpha(theme.late, fade)));
        }
        let ink = if span.state == State::Overdue { theme.late } else { theme.text };
        painter.line_segment([pos2(x - 1.0, bar.top() - 2.0), pos2(x - 1.0, bar.bottom() + 2.0)], Stroke::new(2.0_f32, alpha(ink, fade)));
    }

    fn lane_labels(&self, painter: &Painter, rect: Rect, body: Rect, theme: &Theme, lanes: &[LaneView], lane_y: &dyn Fn(usize) -> f32) {
        let column = Rect::from_min_max(pos2(rect.left(), body.top()), pos2(body.left(), rect.bottom()));
        painter.rect_filled(column, Rounding::ZERO, theme.back);
        painter.line_segment([column.right_top(), column.right_bottom()], Stroke::new(1.0_f32, theme.line));
        let clipped = painter.with_clip_rect(column);
        let most = self.timeline.lanes.iter().map(|lane| lane.minutes).max().unwrap_or(0).max(1) as f32;
        for (index, lane) in self.timeline.lanes.iter().enumerate().filter(|(index, _)| lanes[*index].shown) {
            let y = lane_y(index);
            if lane.reminders {
                clipped.text(pos2(column.left() + 10.0, y + LANE_MIN_H / 2.0), Align2::LEFT_CENTER, "reminders", FontId::proportional(13.5), theme.accent);
                continue;
            }
            clipped.text(pos2(column.left() + 10.0, y + 14.0), Align2::LEFT_CENTER, format!("#{}", lane.name), FontId::proportional(13.5), theme.lane(self.hue(index)));
            let logged = if lane.minutes > 0 { format!("{} logged", hours(lane.minutes)) } else { "no time logged".to_string() };
            clipped.text(pos2(column.left() + 10.0, y + 30.0), Align2::LEFT_CENTER, logged, FontId::proportional(10.5), theme.weak);
            clipped.rect_filled(Rect::from_min_size(pos2(column.left() + 10.0, y + 38.0), vec2(96.0 * lane.minutes as f32 / most, 3.0)), Rounding::same(1.5), alpha(theme.weak, 0.6));
        }
    }
}

fn grid(painter: &Painter, view: &View, theme: &Theme) -> Vec<(f32, String, bool)> {
    let (first, last) = view.visible();
    let (top, bottom) = (view.body.top(), view.body.bottom());
    let line = |x: f32, strong: bool| painter.line_segment([pos2(x, top), pos2(x, bottom)], Stroke::new(1.0_f32, alpha(theme.line, if strong { 1.0 } else { 0.45 })));
    let mut labels = Vec::new();
    let mut majors: Vec<(NaiveDate, String)> = Vec::new();
    let context = if view.px >= 400.0 { Scale::Day } else if view.px >= 45.0 { Scale::Week } else if view.px >= 6.0 { Scale::Month } else { Scale::Year };
    let context_title = |start: NaiveDate| match context {
        Scale::Hour | Scale::Day => start.format("%A, %-d %B %Y").to_string(),
        Scale::Week => format!("Week of {}", start.format("%-d %b %Y")),
        Scale::Month => start.format("%B %Y").to_string(),
        Scale::Year => start.format("%Y").to_string(),
    };
    let mut day = first;
    while day <= last {
        let x = view.starts(day);
        if view.px >= 9.0 && matches!(day.weekday(), Weekday::Sat | Weekday::Sun) && view.px < 400.0 {
            painter.rect_filled(Rect::from_min_max(pos2(x, top), pos2(x + view.px, bottom)), Rounding::ZERO, alpha(theme.line, 0.10));
        }
        if context.start(midnight(day)) == midnight(day) {
            majors.push((day, context_title(day)));
        }
        let monday = day.weekday() == Weekday::Mon;
        if view.px >= 400.0 {
            line(x, true);
            let step = if view.px >= 28800.0 { 5 } else if view.px >= 7200.0 { 15 } else if view.px >= 1800.0 { 60 } else { 180 };
            for minute in (0..1440).step_by(step) {
                let at = x + view.px * minute as f32 / 1440.0;
                if at < view.body.left() - 80.0 || at > view.body.right() {
                    continue;
                }
                if minute > 0 {
                    line(at, minute % 60 == 0 && step < 60);
                }
                labels.push((at + 4.0, format!("{:02}:{:02}", minute / 60, minute % 60), false));
            }
        } else if view.px >= 45.0 {
            line(x, monday);
            labels.push((x + 4.0, day.format("%a %-d").to_string(), false));
        } else if view.px >= 6.0 {
            if view.px >= 18.0 || monday {
                line(x, monday);
                labels.push((x + 3.0, day.format("%-d").to_string(), false));
            }
        } else if day.day() == 1 {
            line(x, day.month() == 1);
            if view.px * 30.0 >= 26.0 {
                labels.push((x + 3.0, day.format("%b").to_string(), false));
            }
        }
        day += Duration::days(1);
    }
    let held = context.start(midnight(view.date(view.left))).date();
    if majors.first().map_or(true, |(start, _)| *start != held) {
        majors.insert(0, (held, context_title(held)));
    }
    for (index, (start, title)) in majors.iter().enumerate() {
        let pinned = (view.starts(*start) + 4.0).max(view.body.left() + 6.0);
        let next = majors.get(index + 1).map(|(next, _)| view.starts(*next));
        if next.map_or(true, |next| pinned < next - 150.0) {
            labels.push((pinned, title.clone(), true));
        } else if view.starts(*start) + 4.0 >= view.body.left() + 6.0 {
            labels.push((view.starts(*start) + 4.0, title.clone(), true));
        }
    }
    labels
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.refresh_if_changed();
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            self.toolbar(ui);
            ui.add_space(4.0);
        });
        if self.selected.is_some() {
            egui::SidePanel::right("details").default_width(260.0).show(ctx, |ui| self.details(ui));
        }
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&ctx.style()).inner_margin(0.0)).show(ctx, |ui| self.timeline(ui));
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}
