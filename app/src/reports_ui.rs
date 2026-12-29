//! The Reports screen: which report, which period (and the dates, or what to look for, when those
//! apply), then the report itself as a table with column headings. As in the C# Money Grove.

use std::cell::RefCell;

use moneygrove_core::{
    dates::add_months,
    reports::{self, periods, Report},
    s, schedule,
    storage,
};
use wxdragon::prelude::*;

use crate::{
    dialogs::{self, problem, DateBox},
    speech::say,
    App, Area, Tags,
};

/// The bar above the list on the Reports screen.
pub struct ReportBar {
    pub panel: Panel,
    kind: Choice,
    period: Choice,
    from: DateBox,
    to: DateBox,
    search: TextCtrl,
    from_row: (StaticText, TextCtrl),
    to_row: (StaticText, TextCtrl),
    search_row: (StaticText, TextCtrl),
    period_row: (StaticText, Choice),
    /// The report itself, as text, and its label. They're on the main window, below the bar.
    pub label: StaticText,
    pub text: TextCtrl,
    pub current: RefCell<Option<Report>>,
}

impl ReportBar {
    pub fn new(parent: &Panel) -> Self {
        let panel = Panel::builder(parent).build();
        let grid = FlexGridSizer::builder(0, 2).with_hgap(10).with_vgap(6).build();
        fn row<W: WxWidget>(panel: &Panel, grid: &FlexGridSizer, label: &str, field: &W) -> StaticText {
            let l = StaticText::builder(panel).with_label(label).build();
            crate::winsys::label_before(l.get_handle(), field.get_handle());
            grid.add(&l, 0, SizerFlag::AlignCenterVertical, 0);
            grid.add(field, 0, SizerFlag::Expand, 0);
            l
        }
        let kind = Choice::builder(&panel).with_choices(reports::ALL.iter().map(|k| s::report_name(k).to_owned()).collect()).build();
        kind.set_selection(0);
        row(&panel, &grid, s::REPORT_LABEL, &kind);
        let period = Choice::builder(&panel).with_choices(periods::KINDS.iter().map(|k| s::period_choice_name(k).to_owned()).collect()).build();
        period.set_selection(0);
        let pl = row(&panel, &grid, s::PERIOD_LABEL, &period);
        let today = schedule::today();
        let from = DateBox::new(&panel, add_months(today, -1));
        let fl = row(&panel, &grid, s::FROM_LABEL, &from.ctrl);
        let to = DateBox::new(&panel, today);
        let tl = row(&panel, &grid, s::TO_LABEL, &to.ctrl);
        let search = TextCtrl::builder(&panel).with_size(Size::new(300, -1)).build();
        let sl = row(&panel, &grid, s::FIND_LABEL, &search);
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add_sizer(&grid, 0, SizerFlag::All, 4);
        panel.set_sizer_and_fit(outer, true);
        let label = StaticText::builder(&panel).build();
        let text = TextCtrl::builder(&panel).build();
        label.show(false);
        text.show(false);
        Self {
            panel,
            label,
            text,
            kind,
            period,
            from_row: (fl, from.ctrl),
            to_row: (tl, to.ctrl),
            search_row: (sl, search),
            period_row: (pl, period),
            from,
            to,
            search,
            current: RefCell::new(None),
        }
    }

    /// Puts the report's text box (made on the main window) in place of the stand-ins.
    pub fn with_text(mut self, label: StaticText, text: TextCtrl) -> Self {
        self.label.destroy();
        self.text.destroy();
        self.label = label;
        self.text = text;
        self
    }

    /// Whether one of the report's choices or the report itself has the focus.
    pub fn has_focus(&self) -> bool {
        self.text.has_focus()
            || self.kind.has_focus()
            || self.period.has_focus()
            || self.from_row.1.has_focus()
            || self.to_row.1.has_focus()
            || self.search_row.1.has_focus()
    }

    fn kind_key(&self) -> &'static str {
        reports::ALL[self.kind.get_selection().map_or(0, |i| i as usize).min(reports::ALL.len() - 1)]
    }

    fn period_key(&self) -> &'static str {
        periods::KINDS[self.period.get_selection().map_or(0, |i| i as usize).min(periods::KINDS.len() - 1)]
    }

    /// Shows only the boxes that apply to the report and period chosen.
    fn arrange(&self) {
        let (kind, period) = (self.kind_key(), self.period_key());
        let goals = kind == reports::GOAL_PROGRESS;
        let custom = period == periods::CUSTOM && !goals;
        self.period_row.0.show(!goals);
        self.period_row.1.show(!goals);
        for (l, f) in [&self.from_row, &self.to_row] {
            l.show(custom);
            f.show(custom);
        }
        self.search_row.0.show(kind == reports::FIND);
        self.search_row.1.show(kind == reports::FIND);
        self.panel.layout();
        self.panel.fit();
    }

    /// Wires the boxes so the report is made again whenever one changes.
    pub fn wire(&self) {
        let again = || {
            if let Some(app) = crate::running() {
                app.fill_report(true);
            }
        };
        self.kind.on_selection_changed(move |_| again());
        self.period.on_selection_changed(move |_| again());
        self.search.on_text_changed(move |_| again());
        for b in [self.from.clone(), self.to.clone()] {
            let b2 = b.clone();
            b.ctrl.on_text_changed(move |_| {
                if b2.is_valid() {
                    again();
                }
            });
        }
    }
}

impl App {
    /// R.
    pub fn show_reports(&self) {
        self.show(Area::Reports, s::SCREEN_REPORTS, s::REPORT_TABLE_NAME);
        self.fill_report(false);
        let auto = self.settings.borrow().report_summary_auto;
        if auto && let Some(r) = self.reports.current.borrow().as_ref() {
            self.say_soon(&r.summary, false);
        }
    }

    /// Makes the report chosen and puts it in the list. `changed`: a box changed, so the summary is said
    /// (when that's turned on) once typing stops.
    pub fn fill_report(&self, changed: bool) {
        if self.area.get() != Area::Reports {
            return;
        }
        let bar = &self.reports;
        bar.arrange();
        let Some(r) = self.with_budget(|b| {
            let p = reports::Period::make(bar.period_key(), b, Some(bar.from.value()), Some(bar.to.value()));
            reports::make(b, bar.kind_key(), &p, &bar.search.get_value())
        }) else {
            return;
        };
        let text = report_text(&r);
        if bar.text.get_value() != text {
            bar.text.set_value(&text);
            bar.text.set_insertion_point(0);
        }
        *self.tags.borrow_mut() = Tags::Ids(Vec::new());
        let summary = r.summary.clone();
        *bar.current.borrow_mut() = Some(r);
        if changed && self.settings.borrow().report_summary_auto {
            self.say_soon(&summary, false);
        }
    }

    /// S on the Reports screen.
    pub fn speak_report_summary(&self) {
        if let Some(r) = self.reports.current.borrow().as_ref() {
            say(&r.summary);
        }
    }

    pub fn save_report(&self) {
        let Some(r) = self.reports.current.borrow().clone() else { return };
        let name = format!("{} {}", r.title, r.period).replace(['/', ':'], "-");
        let folder = dirs_documents();
        let Some(path) = dialogs::file_with(&self.frame, &dialogs::bare(s::MENU_SAVE_REPORT), &folder, &format!("{name}.html"), true, s::SAVE_REPORT_FILTER) else { return };
        let csv = path.to_lowercase().ends_with(".csv");
        let mut path = path;
        if !csv && !path.to_lowercase().ends_with(".html") && !path.to_lowercase().ends_with(".htm") {
            path.push_str(".html");
        }
        // With a byte-order mark, as the C# wrote, so Excel reads the CSV's accents right.
        let text = format!("\u{feff}{}", if csv { reports::csv(&r) } else { reports::html(&r) });
        match std::fs::write(&path, text) {
            Ok(()) => say(&s::report_saved(std::path::Path::new(&path).file_name().and_then(|f| f.to_str()).unwrap_or(&path))),
            Err(e) => problem(&self.frame, &e.to_string()),
        }
    }

    /// Opens the report as a web page in the browser, ready to print with Control P.
    pub fn print_report(&self) {
        let Some(r) = self.reports.current.borrow().clone() else { return };
        let path = std::env::temp_dir().join("Money Grove report.html");
        match std::fs::write(&path, reports::html(&r)) {
            Ok(()) => {
                crate::winsys::open(&path.to_string_lossy());
                say(crate::preview::REPORT_OPENED_TO_PRINT);
            }
            Err(e) => problem(&self.frame, &s::print_failed(&e.to_string())),
        }
    }

    pub fn toggle_auto_summary(&self) {
        let on = {
            let mut st = self.settings.borrow_mut();
            st.report_summary_auto = !st.report_summary_auto;
            storage::save_app_settings(&st);
            st.report_summary_auto
        };
        self.update_checks();
        say(if on { s::AUTO_SUMMARY_ON } else { s::AUTO_SUMMARY_OFF });
    }
}

/// The report as lines to read: its name and period, its main point, then one line a row, each number
/// with its column's name ("Jodie's Checking: Money in $696.68, Money out $555.34, ...").
pub fn report_text(r: &Report) -> String {
    // Goal progress is always as of today, so it has no period to say.
    let no_period = r.period.is_empty() || r.title == s::report_name(reports::GOAL_PROGRESS);
    let mut lines = vec![if no_period { r.title.clone() } else { format!("{}, {}", r.title, r.period) }];
    if !r.summary.is_empty() {
        lines.push(r.summary.clone());
    }
    lines.push(String::new());
    if r.rows.is_empty() && r.empty != r.summary {
        lines.push(r.empty.clone());
    }
    for cells in &r.rows {
        let mut parts = Vec::new();
        for (i, c) in cells.iter().enumerate() {
            let c = c.trim();
            if c.is_empty() {
                continue;
            }
            let name = r.columns.get(i).map(|n| n.trim()).unwrap_or("");
            parts.push(if i == 0 || name.is_empty() { c.to_owned() } else { format!("{name} {c}") });
        }
        let line = match parts.split_first() {
            Some((first, rest)) if !rest.is_empty() => format!("{first}: {}", rest.join(", ")),
            Some((first, _)) => first.clone(),
            None => continue,
        };
        lines.push(line);
    }
    lines.join("\r\n")
}

fn dirs_documents() -> String {
    std::env::var("USERPROFILE").map(|h| format!("{h}\\Documents")).unwrap_or_default()
}
