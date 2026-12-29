//! The first run and the setup assistant, as one window whose pages change: Back, Next and Cancel, with the
//! step and its question said as you move onto each page, so the screen reader doesn't read the window again
//! between steps. First run asks where to keep the files, then offers to set up now or later. Setup never
//! erases anything and can be run again from the File menu. As in the C# Money Grove.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use moneygrove_core::{
    ledger,
    model::{Budget, opening_speech},
    s,
    storage::{self, AppSettings},
};
use wxdragon::prelude::*;

use crate::{
    App,
    dialogs::{self, problem},
};

#[derive(Clone, Copy, PartialEq)]
enum SetupEnd {
    Finished,
    Postponed,
    Stopped,
}

#[derive(Clone)]
enum Body {
    Choice { question: String, choices: Vec<String>, default: usize },
    Folder { start: String },
    Done { text: String },
}

enum Answer {
    Choice(usize),
    Folder(String),
    Done,
}

/// What Next does: go to a page (forgetting the pages before it, so Back can't undo an account that's in),
/// stay on this page, or finish.
enum Step {
    Go(Page, bool),
    Stay,
    Finish,
}

type Next = Rc<dyn Fn(&Rc<App>, &Ctx, Answer) -> Step>;

#[derive(Clone)]
struct Page {
    title: String,
    body: Body,
    can_back: bool,
    next_label: Option<&'static str>,
    next: Next,
}

/// What the pages share: the window (for forms opened over it) and how setup ended.
struct Ctx {
    dialog: Dialog,
    end: Cell<SetupEnd>,
}

/// The controls of the page showing, to read its answer.
enum Current {
    Choice(RadioBox),
    Folder(TextCtrl),
    Done,
}

struct Wizard {
    app: Rc<App>,
    ctx: Ctx,
    panel: RefCell<Option<Panel>>,
    holder: BoxSizer,
    page: RefCell<Option<Page>>,
    history: RefCell<Vec<Page>>,
    current: RefCell<Option<Current>>,
    back: Button,
    next: Button,
    finished: Cell<bool>,
}

fn step(n: usize, name: &str) -> String {
    s::step_title(n, 4, name)
}

fn choice_page(title: String, question: &str, choices: Vec<String>, default: usize, next: impl Fn(&Rc<App>, &Ctx, usize) -> Step + 'static) -> Page {
    Page {
        title,
        body: Body::Choice { question: question.to_owned(), choices, default },
        can_back: true,
        next_label: None,
        next: Rc::new(move |app, ctx, ans| match ans {
            Answer::Choice(i) => next(app, ctx, i),
            _ => Step::Stay,
        }),
    }
}

impl Wizard {
    fn show_page(&self, page: Page, move_focus: bool) {
        let dialog = self.ctx.dialog;
        let old = self.panel.borrow_mut().take();
        let panel = Panel::builder(&dialog).build();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let (current, target): (Current, Option<(Box<dyn Fn()>, *mut std::ffi::c_void)>) = match &page.body {
            Body::Choice { question, choices, default } => {
                // The group's name is the step and its question, said once as you move onto the first choice.
                let names: Vec<&str> = choices.iter().map(String::as_str).collect();
                let radio = RadioBox::builder(&panel, &names).with_label(&format!("{}. {question}", page.title)).with_major_dimension(1).build();
                radio.set_selection((*default).min(choices.len().saturating_sub(1)) as i32);
                sizer.add(&radio, 1, SizerFlag::Expand | SizerFlag::All, 4);
                (Current::Choice(radio), Some((Box::new(move || radio.set_focus()), radio.get_handle())))
            }
            Body::Folder { start } => {
                let heading = StaticText::builder(&panel).with_label(&page.title).build();
                sizer.add(&heading, 0, SizerFlag::All, 4);
                let welcome = StaticText::builder(&panel).with_label(s::WELCOME).build();
                welcome.wrap(520);
                sizer.add(&welcome, 0, SizerFlag::All, 4);
                let label = StaticText::builder(&panel).with_label(s::FOLDER_LABEL).build();
                let path = TextCtrl::builder(&panel).with_value(start).with_size(Size::new(460, -1)).build();
                crate::winsys::label_before(label.get_handle(), path.get_handle());
                sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Top, 4);
                sizer.add(&path, 0, SizerFlag::Expand | SizerFlag::All, 4);
                let browse = Button::builder(&panel).with_label(s::BROWSE_BUTTON).build();
                sizer.add(&browse, 0, SizerFlag::All, 4);
                browse.on_click(move |_| {
                    let dd = DirDialog::builder(&dialog, s::FOLDER_BROWSE_DESCRIPTION, path.get_value().trim()).build();
                    if dd.show_modal() == ID_OK
                        && let Some(p) = dd.get_path()
                    {
                        path.set_value(&p);
                    }
                    path.set_focus();
                });
                (Current::Folder(path), Some((Box::new(move || path.set_focus()), path.get_handle())))
            }
            Body::Done { text } => {
                let heading = StaticText::builder(&panel).with_label(s::SETUP_DONE_GROUP).build();
                sizer.add(&heading, 0, SizerFlag::All, 4);
                let label = StaticText::builder(&panel).with_label(s::YOUR_CHOICES_LABEL).build();
                let box_ = TextCtrl::builder(&panel)
                    .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
                    .with_value(&text.replace('\n', "\r\n"))
                    .with_size(Size::new(520, 170))
                    .build();
                crate::winsys::label_before(label.get_handle(), box_.get_handle());
                sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Top, 4);
                sizer.add(&box_, 1, SizerFlag::Expand | SizerFlag::All, 4);
                // Start at the top with nothing selected, so the screen reader reads the first line.
                (
                    Current::Done,
                    Some((
                        Box::new(move || {
                            box_.set_focus();
                            box_.set_insertion_point(0);
                        }),
                        box_.get_handle(),
                    )),
                )
            }
        };
        panel.set_sizer(sizer, true);
        self.holder.add(&panel, 1, SizerFlag::Expand | SizerFlag::All, 10);
        // The page comes before the buttons, for Tab and for the screen reader.
        panel.move_before_in_tab_order(&self.back);
        crate::winsys::label_before(panel.get_handle(), self.back.get_handle());
        self.back.enable(!self.history.borrow().is_empty() && page.can_back);
        self.next.set_label(page.next_label.unwrap_or(s::NEXT_BUTTON));
        dialog.layout();
        dialog.fit();
        dialog.centre();
        // Move onto the new page BEFORE the old one goes, so the focus never falls back to the main window,
        // where the screen reader would read Home between steps.
        if let Some((focus, handle)) = target {
            focus();
            if !move_focus {
                crate::winsys::focus_when_shown(handle);
            }
        }
        if let Some(o) = old {
            o.destroy();
            dialog.layout();
            dialog.fit();
        }
        *self.panel.borrow_mut() = Some(panel);
        *self.current.borrow_mut() = Some(current);
        *self.page.borrow_mut() = Some(page);
    }

    fn answer(&self) -> Answer {
        match self.current.borrow().as_ref() {
            Some(Current::Choice(r)) => Answer::Choice(r.get_selection().max(0) as usize),
            Some(Current::Folder(t)) => Answer::Folder(t.get_value()),
            _ => Answer::Done,
        }
    }

    fn go_next(self: &Rc<Self>) {
        let Some(page) = self.page.borrow().clone() else { return };
        let answer = self.answer();
        match (page.next)(&self.app, &self.ctx, answer) {
            Step::Stay => {}
            Step::Finish => {
                self.finished.set(true);
                self.ctx.dialog.end_modal(ID_OK);
            }
            Step::Go(next, forget) => {
                if forget {
                    self.history.borrow_mut().clear();
                } else {
                    self.history.borrow_mut().push(page);
                }
                self.show_page(next, true);
            }
        }
    }

    fn go_back(self: &Rc<Self>) {
        let Some(prev) = self.history.borrow_mut().pop() else { return };
        self.show_page(prev, true);
    }
}

impl App {
    /// The very first time Money Grove opens: where to keep the files, then setup now or later. Closing it
    /// before a folder is chosen closes Money Grove, since nothing was set up.
    pub fn first_run(self: &Rc<Self>) {
        let done = self.run_wizard(self.folder_page());
        if !done && !self.settings.borrow().first_run_done {
            self.frame.close(true);
        }
    }

    /// After a new budget is made: set it up now or later.
    pub fn ask_setup_now_or_later(self: &Rc<Self>) {
        self.run_wizard(self.now_or_later_page());
    }

    /// File menu, Setup assistant, and Run setup on Home.
    pub fn run_setup_assistant(self: &Rc<Self>) {
        if self.with_budget(|_| ()).is_none() {
            return;
        }
        self.run_wizard(self.accounts_start_page());
    }

    /// False if the window was closed with Cancel or Escape.
    fn run_wizard(self: &Rc<Self>, first: Page) -> bool {
        let dialog = Dialog::builder(&self.frame, s::SETUP_WINDOW_SUFFIX).build();
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        let holder = BoxSizer::builder(Orientation::Vertical).build();
        outer.add_sizer(&holder, 1, SizerFlag::Expand, 0);
        let back = Button::builder(&dialog).with_label(s::BACK_BUTTON).build();
        let next = Button::builder(&dialog).with_label(s::NEXT_BUTTON).build();
        let cancel = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CANCEL_BUTTON).build();
        next.set_default();
        dialog.set_escape_id(ID_CANCEL);
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        row.add_stretch_spacer(1);
        for b in [&back, &next, &cancel] {
            row.add(b, 0, SizerFlag::Left, 8);
        }
        outer.add_sizer(&row, 0, SizerFlag::Expand | SizerFlag::All, 12);
        dialog.set_sizer(outer, true);
        let w = Rc::new(Wizard {
            app: self.clone(),
            ctx: Ctx { dialog, end: Cell::new(SetupEnd::Stopped) },
            panel: RefCell::new(None),
            holder,
            page: RefCell::new(None),
            history: RefCell::new(Vec::new()),
            current: RefCell::new(None),
            back,
            next,
            finished: Cell::new(false),
        });
        let wn = Rc::downgrade(&w);
        next.on_click(move |_| {
            if let Some(w) = wn.upgrade() {
                w.go_next();
            }
        });
        let wb = Rc::downgrade(&w);
        back.on_click(move |_| {
            if let Some(w) = wb.upgrade() {
                w.go_back();
            }
        });
        // Back and Next, and Cancel, stay after the page for Tab: the page is put first.
        w.show_page(first, false);
        dialog.show_modal();
        let done = w.finished.get();
        let end = if done { w.ctx.end.get() } else { SetupEnd::Stopped };
        *w.current.borrow_mut() = None;
        dialog.destroy();
        drop(w);
        if self.with_budget(|_| ()).is_none() {
            return done;
        }
        self.show_home(None, false);
        match end {
            SetupEnd::Finished => {
                if let Some(t) = self.with_budget(ledger::opening_summary) {
                    self.say_soon(&t, false);
                }
            }
            SetupEnd::Postponed => self.say_soon(s::SETUP_POSTPONED, false),
            SetupEnd::Stopped => self.say_soon(s::SETUP_STOPPED, false),
        }
        done
    }

    // ----- first run: the folder -----

    fn folder_page(self: &Rc<Self>) -> Page {
        let start = self.settings.borrow().data_folder.clone().unwrap_or_else(|| storage::default_data_folder().to_string_lossy().into_owned());
        Page {
            title: s::FOLDER_TITLE.to_owned(),
            body: Body::Folder { start },
            can_back: false,
            next_label: None,
            next: Rc::new(|app, ctx, ans| {
                let Answer::Folder(text) = ans else { return Step::Stay };
                let folder = text.trim().to_owned();
                let made = (|| -> Result<String, String> {
                    if folder.is_empty() {
                        return Err(s::FOLDER_EMPTY.to_owned());
                    }
                    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                    let file = Path::new(&folder).join(s::DEFAULT_BUDGET_FILE_NAME);
                    if !file.exists() {
                        let name = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        let mut b = Budget { name, ..Budget::default() };
                        b.fix_up();
                        storage::save_budget(&file, &b, None).map_err(|e| e.to_string())?;
                    }
                    Ok(file.to_string_lossy().into_owned())
                })();
                match made {
                    Ok(file) => {
                        {
                            let mut st = app.settings.borrow_mut();
                            st.data_folder = Some(folder);
                            st.first_run_done = true;
                            storage::save_app_settings(&st);
                        }
                        if !app.open_budget(&file, false) {
                            return Step::Stay;
                        }
                        Step::Go(app.now_or_later_page(), true)
                    }
                    Err(why) => {
                        problem(&ctx.dialog, &s::folder_problem(&why));
                        Step::Stay
                    }
                }
            }),
        }
    }

    fn now_or_later_page(self: &Rc<Self>) -> Page {
        let mut page = choice_page(s::SETUP_TITLE_SHORT.to_owned(), s::SETUP_NOW_OR_LATER, vec![s::SETUP_NOW.into(), s::SETUP_LATER.into()], 0, |app, ctx, choice| {
            if choice == 1 {
                ctx.end.set(SetupEnd::Postponed);
                return Step::Finish;
            }
            Step::Go(app.accounts_start_page(), false)
        });
        page.can_back = false;
        page
    }

    // ----- step 1: accounts -----

    fn accounts_start_page(self: &Rc<Self>) -> Page {
        if self.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false) { self.more_accounts_page() } else { self.first_account_way_page() }
    }

    /// Types an account in, over the setup window. True when one was added.
    fn type_account(self: &Rc<Self>, ctx: &Ctx, step_name: &str) -> bool {
        let Some(a) = dialogs::account(&ctx.dialog, &step(1, step_name), None, true) else { return false };
        let (id, name) = (a.id.clone(), a.name.clone());
        self.change(&s::undo_add_account(&name), Some(id), |b| b.accounts.push(a));
        true
    }

    /// The first account: typed in, or brought in from a file with all its transactions.
    fn first_account_way_page(self: &Rc<Self>) -> Page {
        choice_page(step(1, s::STEP_FIRST_ACCOUNT), s::FIRST_ACCOUNT_HOW, vec![s::FIRST_ACCOUNT_TYPED.into(), s::FIRST_ACCOUNT_FROM_FILE.into()], 0, |app, ctx, choice| {
            let added = if choice == 0 { app.type_account(ctx, s::STEP_FIRST_ACCOUNT) } else { app.import_statement_over(&ctx.dialog, true) };
            // Cancelled: stay here. Added: going back mustn't bring it in twice.
            if added { Step::Go(app.more_accounts_page(), true) } else { Step::Stay }
        })
    }

    fn more_accounts_page(self: &Rc<Self>) -> Page {
        let names: Vec<String> = self.with_budget(|b| b.open_accounts().map(|a| a.name.clone()).collect()).unwrap_or_default();
        choice_page(
            step(1, s::STEP_MORE_ACCOUNTS),
            &s::more_accounts_question(&names),
            vec![s::NO_MORE_ACCOUNTS.into(), s::ADD_ANOTHER_ACCOUNT.into(), s::ANOTHER_FROM_FILE.into()],
            0,
            |app, ctx, choice| match choice {
                1 => {
                    if app.type_account(ctx, s::STEP_ANOTHER_ACCOUNT) {
                        Step::Go(app.more_accounts_page(), true)
                    } else {
                        Step::Stay
                    }
                }
                2 => {
                    if app.import_statement_over(&ctx.dialog, true) {
                        Step::Go(app.more_accounts_page(), true)
                    } else {
                        Step::Stay
                    }
                }
                _ => Step::Go(app.opening_page(), false),
            },
        )
    }

    // ----- step 2: what to say at opening -----

    fn opening_page(self: &Rc<Self>) -> Page {
        let modes = [opening_speech::COMBINATION, opening_speech::ALL_TOTAL, opening_speech::MAIN_ACCOUNT];
        let current = self.with_budget(|b| b.settings.opening_speech.clone()).flatten().and_then(|m| modes.iter().position(|x| *x == m)).unwrap_or(0);
        choice_page(
            step(2, s::STEP_OPENING),
            s::OPENING_QUESTION,
            vec![s::OPENING_COMBINATION.into(), s::OPENING_ALL_TOTAL.into(), s::OPENING_MAIN.into()],
            current,
            move |app, _, choice| {
                let mode = modes[choice.min(2)];
                if mode == opening_speech::MAIN_ACCOUNT {
                    return Step::Go(app.main_account_page(), false);
                }
                app.change(s::UNDO_SETTING, None, move |b| b.settings.opening_speech = Some(mode.into()));
                Step::Go(app.look_ahead_page(), false)
            },
        )
    }

    fn main_account_page(self: &Rc<Self>) -> Page {
        let (open, main): (Vec<(String, String)>, Option<String>) = self
            .with_budget(|b| (b.open_accounts().map(|a| (a.id.clone(), a.name.clone())).collect(), b.settings.main_account_id.clone()))
            .unwrap_or_default();
        let current = open.iter().position(|(id, _)| Some(id) == main.as_ref()).unwrap_or(0);
        let names = open.iter().map(|(_, n)| n.clone()).collect();
        choice_page(step(2, s::STEP_OPENING), s::WHICH_MAIN_ACCOUNT, names, current, move |app, _, choice| {
            let Some((id, _)) = open.get(choice).cloned() else { return Step::Stay };
            app.change(s::UNDO_SETTING, None, move |b| {
                b.settings.opening_speech = Some(opening_speech::MAIN_ACCOUNT.into());
                b.settings.main_account_id = Some(id);
            });
            Step::Go(app.look_ahead_page(), false)
        })
    }

    // ----- step 3: looking ahead -----

    fn look_ahead_page(self: &Rc<Self>) -> Page {
        let labels = (2..=7).map(s::days_choice).collect();
        let current = self.with_budget(|b| (b.settings.look_ahead_days - 2).clamp(0, 5) as usize).unwrap_or(0);
        choice_page(step(3, s::STEP_LOOK_AHEAD), s::LOOK_AHEAD_QUESTION, labels, current, |app, _, choice| {
            let days = choice as i32 + 2;
            app.change(s::UNDO_SETTING, None, move |b| b.settings.look_ahead_days = days);
            Step::Go(app.style_page(), false)
        })
    }

    // ----- step 4: budgeting style -----

    fn style_page(self: &Rc<Self>) -> Page {
        let style = self.with_budget(|b| b.settings.budget_style.clone().unwrap_or_default()).unwrap_or_default();
        let current = if style.is_empty() { s::STYLE_VALUES.len() - 1 } else { s::STYLE_VALUES.iter().position(|v| *v == style).unwrap_or(0) };
        choice_page(step(4, s::STEP_STYLE), s::STYLE_QUESTION, s::STYLE_CHOICES.iter().map(|c| (*c).to_owned()).collect(), current, |app, _, choice| {
            let style = s::STYLE_VALUES[choice.min(s::STYLE_VALUES.len() - 1)];
            app.change(s::UNDO_STYLE, None, move |b| b.settings.budget_style = Some(style.into()));
            if let Some(id) = app.with_budget(|b| b.id.clone()).flatten() {
                let mut st = app.settings.borrow_mut();
                AppSettings::local_set(&mut st.style_by_budget, &id, (!style.is_empty()).then_some(style));
                storage::save_app_settings(&st);
            }
            Step::Go(app.done_page(), false)
        })
    }

    // ----- done: read back the choices -----

    fn done_page(self: &Rc<Self>) -> Page {
        let text = self.with_budget(s::setup_wrap_up).unwrap_or_default();
        Page {
            title: s::SETUP_DONE_TITLE.to_owned(),
            body: Body::Done { text },
            can_back: true,
            next_label: Some(s::FINISH_BUTTON),
            next: Rc::new(|app, ctx, _| {
                app.change(s::UNDO_SETUP, None, |b| b.settings.setup_finished = true);
                ctx.end.set(SetupEnd::Finished);
                Step::Finish
            }),
        }
    }
}
