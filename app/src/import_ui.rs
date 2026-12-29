//! Bringing in a statement or a Money Talks file: choosing the file and the account, checking a CSV file's
//! columns, the review list (one checkable line per transaction saying what will happen to it), and the
//! questions an import leaves in Needs attention. As in the C# Money Grove.

use std::cell::RefCell;
use std::rc::Rc;

use moneygrove_core::{
    end_of_month, importer,
    model::{Account, account_types, date_text},
    pdf_text::{PdfText, ReadError},
    s, schedule,
    statement::{self, Statement},
    statement_files::{self as files, CsvMap, FileType, Rows},
    storage,
};
use wxdragon::prelude::*;

use crate::{
    App,
    dialogs::{self, Rows as FormRows, choose, info, problem, start_at},
    sounds::{self, Sound},
    speech::say,
};

/// Reads the file again with the choices made in the review (amounts without a sign are money out; day first).
type Reread = Rc<dyn Fn(bool, bool) -> Result<Statement, ReadError>>;

const WRONG: i32 = 1001;

impl App {
    /// Control Shift A, and Add account on Home: type the account in, or bring it in from a file.
    pub fn add_account_ask(self: &Rc<Self>) {
        let Some(how) = choose(&self.frame, s::ADD_ACCOUNT_TITLE, s::ADD_ACCOUNT_HOW, &[s::FIRST_ACCOUNT_TYPED, s::FIRST_ACCOUNT_FROM_FILE], 0, None) else { return };
        if how == 0 {
            self.add_account();
        } else {
            self.import_statement(true);
        }
    }

    /// Control I. Imports a statement or Money Talks file; `as_new_account`: the file becomes a new account,
    /// filled in from what it says, with all its transactions. True when something was imported.
    pub fn import_statement(self: &Rc<Self>, as_new_account: bool) -> bool {
        let frame = self.frame;
        self.import_statement_over(&frame, as_new_account)
    }

    /// The same, with its windows over `parent` (the setup assistant, when it's open).
    pub fn import_statement_over(self: &Rc<Self>, parent: &dyn WxWidget, as_new_account: bool) -> bool {
        let folder = {
            let st = self.settings.borrow();
            let home = std::env::var("USERPROFILE").unwrap_or_default();
            let downloads = format!("{home}\\Downloads");
            match st.last_import_folder.clone().filter(|f| std::path::Path::new(f).is_dir()) {
                Some(f) => f,
                None if std::path::Path::new(&downloads).is_dir() => downloads,
                None => format!("{home}\\Documents"),
            }
        };
        let title = if as_new_account { s::NEW_ACCOUNT_FILE_TITLE } else { s::IMPORT_FILE_TITLE };
        let Some(path) = dialogs::file_with(parent, title, &folder, "", false, s::IMPORT_FILE_FILTER) else { return false };
        {
            let mut st = self.settings.borrow_mut();
            st.last_import_folder = std::path::Path::new(&path).parent().map(|p| p.to_string_lossy().into_owned());
            storage::save_app_settings(&st);
        }
        let file_name = std::path::Path::new(&path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        let stem = std::path::Path::new(&path).file_stem().map(|f| f.to_string_lossy().trim().to_owned()).unwrap_or_default();
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(e) => {
                problem(parent, &s::import_could_not_read(&file_name, &e.to_string()));
                return false;
            }
        };
        let any_open = self.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false);
        let kind = files::detect(&path, &data);

        // A Money Talks file holds a whole account: it can come in as a new account.
        let mut new_account: Option<Account> = None;
        if kind == FileType::Mtf {
            new_account = self.money_talks_account(parent, &stem, &data, !as_new_account);
            if new_account.is_none() && (as_new_account || !any_open) {
                return false;
            }
        }
        // Any other file as a new account: read it with a stand-in account, then fill the account in from what it says.
        let mut draft: Option<Account> = None;
        if new_account.is_none() && (as_new_account || !any_open) {
            draft = Some(Account { name: stem.clone(), data_source: "file".into(), ..Account::default() });
        }
        // The account showing, or the one picked on Home; otherwise ask.
        let mut account = new_account.clone().or_else(|| draft.clone());
        if account.is_none()
            && let Some(id) = self.context_account(false)
        {
            account = self.with_budget(|b| b.find_account(Some(&id)).cloned()).flatten();
        }
        if account.is_none() {
            let (open, main) = self
                .with_budget(|b| (b.open_accounts().cloned().collect::<Vec<_>>(), end_of_month::main_account(b).map(|a| a.id.clone())))
                .unwrap_or_default();
            if open.len() == 1 {
                account = Some(open[0].clone());
            } else {
                let names: Vec<&str> = open.iter().map(|a| a.name.as_str()).collect();
                let default = open.iter().position(|a| Some(&a.id) == main.as_ref()).unwrap_or(0);
                let Some(i) = choose(parent, s::IMPORT_WHICH_ACCOUNT_TITLE, s::IMPORT_WHICH_ACCOUNT, &names, default, None) else { return false };
                account = Some(open[i].clone());
            }
        }
        let Some(mut a) = account else { return false };

        // Read it, with the choices saved for this account the last time.
        let signs = a.import_unsigned.as_deref().map(|u| u == "out");
        let saved_day_first = a.import_unsigned.is_some().then_some(a.import_day_first);
        let csv_map: Rc<RefCell<Option<CsvMap>>> = Rc::new(RefCell::new(None));
        let mut change_columns: Option<Rc<dyn Fn(&Dialog) -> bool>> = None;
        let read: Reread;
        let st: Statement;
        let attempt = (|| -> Result<(Statement, Reread), ReadError> {
            match kind {
                FileType::Pdf => {
                    let lines = Rc::new(PdfText::new(data.clone())?.lines()?);
                    let mut st = statement::read(&lines, signs, saved_day_first)?;
                    // A saved way of reading that no longer adds up, when the other way does: go with the statement.
                    if let Some(sg) = signs
                        && !st.adds_up()
                        && let Ok(other) = statement::read(&lines, Some(!sg), Some(a.import_day_first))
                        && other.adds_up()
                    {
                        st = other;
                    }
                    let l = lines.clone();
                    Ok((st, Rc::new(move |u, df| statement::read(&l, Some(u), Some(df)))))
                }
                FileType::Ofx => {
                    let st = files::read_ofx(&files::text(&data))?;
                    let fixed = st.clone();
                    Ok((st, Rc::new(move |_, _| Ok(fixed.clone()))))
                }
                FileType::Mtf => {
                    let text = Rc::new(files::text(&data));
                    let st = files::read_mtf(&text, saved_day_first)?;
                    Ok((st, Rc::new(move |_, df| files::read_mtf(&text, Some(df)))))
                }
                FileType::Qif => {
                    let text = Rc::new(files::text(&data));
                    let st = files::read_qif(&text, saved_day_first)?;
                    Ok((st, Rc::new(move |_, df| files::read_qif(&text, Some(df)))))
                }
                FileType::Csv => Err(ReadError(String::new())),
            }
        })();
        if kind == FileType::Csv {
            let rows: Rc<Rows> = Rc::new(files::csv_rows(&files::text(&data)));
            if rows.is_empty() {
                problem(parent, &s::import_could_not_read(&file_name, s::FILE_NO_TRANSACTIONS));
                return false;
            }
            let saved = a.import_csv_columns.as_deref().and_then(CsvMap::parse);
            let guess = files::guess(&rows);
            let mut map = None;
            if let Some(sv) = saved.filter(|m| m.fits(&rows)) {
                map = Some(sv);
            } else if files::confident(&rows, &guess) {
                // The headings say plainly what's what: no questions.
                map = Some(guess.clone());
            } else if let Ok(probe) = files::read_csv(&rows, &guess, files::guess_unsigned_is_out(&rows, &guess, Some(&a)), guess.day_first)
                && let Some(first) = probe.lines.first()
            {
                // Not sure: check one transaction in plain words, and only ask about columns if that came out wrong.
                let Some(ans) = choose(parent, s::CSV_CHECK_TITLE, &s::csv_check_question(first), &[s::CSV_CHECK_YES, s::CSV_CHECK_NO], 0, None) else { return false };
                if ans == 0 {
                    map = Some(guess.clone());
                }
            }
            let map = match map {
                Some(m) => m,
                // The first time for this account (or a file laid out differently): check the columns.
                None => match csv_columns(parent, &rows, &guess) {
                    Some(m) => m,
                    None => return false,
                },
            };
            *csv_map.borrow_mut() = Some(map.clone());
            let (r2, m2) = (rows.clone(), csv_map.clone());
            read = Rc::new(move |u, df| files::read_csv(&r2, m2.borrow().as_ref().unwrap(), u, df));
            let (r3, m3) = (rows.clone(), csv_map.clone());
            change_columns = Some(Rc::new(move |parent: &Dialog| {
                let current = m3.borrow().clone().unwrap();
                match csv_columns(parent, &r3, &current) {
                    Some(m) => {
                        *m3.borrow_mut() = Some(m);
                        true
                    }
                    None => false,
                }
            }));
            let unsigned = signs.unwrap_or_else(|| files::guess_unsigned_is_out(&rows, &map, Some(&a)));
            st = match files::read_csv(&rows, &map, unsigned, saved_day_first.unwrap_or(guess.day_first)) {
                Ok(st) => st,
                Err(e) => {
                    problem(parent, &s::import_could_not_read(&file_name, &e.0));
                    return false;
                }
            };
        } else {
            match attempt {
                Ok((s0, r0)) => {
                    st = s0;
                    read = r0;
                }
                Err(e) => {
                    problem(parent, &s::import_could_not_read(&file_name, &e.0));
                    return false;
                }
            }
        }

        if let Some(d) = draft {
            let Some(made) = self.account_from_statement(parent, d, &st) else { return false };
            new_account = Some(made.clone());
            a = made;
        }

        let Some(review) = self.review_import(parent, &a, read, st, change_columns) else { return false };
        let id = a.id.clone();
        let name = a.name.clone();
        let adding = new_account;
        let map_text = csv_map.borrow().as_ref().map(|m| m.to_string());
        let mut items = review.items;
        let result: Rc<RefCell<importer::ImportResult>> = Rc::new(RefCell::new(Default::default()));
        let res = result.clone();
        let (unsigned_out, day_first) = (review.unsigned_out, review.day_first);
        let aid = id.clone();
        let select = (self.area.get() != crate::Area::Account).then(|| id.clone());
        self.change(&s::undo_import(&name), select, move |b| {
            if let Some(n) = adding {
                b.accounts.push(n);
            }
            if let Some(acc) = b.find_account_mut(&aid) {
                acc.import_unsigned = Some(if unsigned_out { "out" } else { "in" }.into());
                acc.import_day_first = day_first;
                if let Some(m) = map_text {
                    acc.import_csv_columns = Some(m);
                }
            }
            *res.borrow_mut() = importer::apply(b, &aid, &mut items);
        });
        let result = result.borrow().clone();
        let stmt = review.statement;
        // Up to the statement's last date, counting what's cleared and everything that came from a statement.
        let diff = self
            .with_budget(|b| {
                let end = date_text(stmt.lines.iter().map(|l| l.date).max()?);
                let after = b.find_account(Some(&id))?;
                let mine = after.starting_balance
                    + b.transactions
                        .iter()
                        .filter(|t| t.account_id.as_deref() == Some(id.as_str()) && t.date.as_str() <= end.as_str() && (t.cleared || t.import_key.is_some()))
                        .map(|t| t.amount)
                        .sum::<rust_decimal::Decimal>();
                Some(mine - stmt.end_balance?)
            })
            .flatten();
        let said = s::import_done(&result, &name, &stmt, diff);
        if result.cleared > 0 || result.bills_paid > 0 || result.transfers > 0 || result.added > 0 {
            sounds::play(Sound::Cleared);
        }
        say(&said);
        true
    }

    /// Fills in a new account from a statement: its starting balance (from the statement, or worked back from
    /// the ending balance) and the date of its first transaction, shown in the account form to check.
    fn account_from_statement(&self, parent: &dyn WxWidget, mut draft: Account, st: &Statement) -> Option<Account> {
        let Some(first) = st.lines.iter().map(|l| l.date).min() else {
            problem(parent, s::FILE_NO_TRANSACTIONS);
            return None;
        };
        let total: rust_decimal::Decimal = st.lines.iter().map(|l| l.amount).sum();
        let start = st.start_balance.or_else(|| st.end_balance.map(|e| e - total));
        draft.starting_balance = start.unwrap_or_default();
        draft.starting_date = date_text(first);
        if start.is_none() {
            info(parent, &s::statement_no_balance(first));
        }
        dialogs::account(parent, s::STATEMENT_ACCOUNT_TITLE, Some(&draft), true)
    }

    /// For a Money Talks file: add it as a new account (filled in from the file, for you to check), or bring it
    /// into an account you already have. The new account, not yet added, or None for an existing one.
    fn money_talks_account(&self, parent: &dyn WxWidget, name: &str, data: &[u8], ask_existing: bool) -> Option<Account> {
        let any_open = self.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false);
        if ask_existing && any_open {
            let new = s::mtf_new_account(name);
            let pick = choose(parent, s::MTF_TITLE, s::MTF_QUESTION, &[new.as_str(), s::MTF_EXISTING], 0, None)?;
            if pick != 0 {
                return None;
            }
        }
        let text = files::text(data);
        let info = files::mtf_header(&text);
        let first = files::read_mtf(&text, None).ok().and_then(|st| st.lines.iter().map(|l| l.date).min()).unwrap_or_else(schedule::today);
        let draft = Account {
            name: name.to_owned(),
            kind: account_types::CHECKING.into(),
            starting_balance: info.start_balance,
            starting_date: date_text(first),
            buffer: info.min_balance,
            data_source: "file".into(),
            ..Account::default()
        };
        dialogs::account(parent, s::MTF_ACCOUNT_TITLE, Some(&draft), true)
    }

    /// Enter on an import question in Needs attention: which of your entries it is, a new one, or neither.
    pub fn answer_import_question(self: &Rc<Self>, question_id: &str) {
        let Some((q, cands)) = self
            .with_budget(|b| {
                let q = b.import_questions.iter().find(|x| x.id == question_id)?.clone();
                let cands: Vec<(String, String)> = q.candidate_ids.iter().filter_map(|id| b.find_txn(Some(id))).map(|t| (t.id.clone(), s::import_candidate(t))).collect();
                Some((q, cands))
            })
            .flatten()
        else {
            return;
        };
        let mut choices: Vec<&str> = cands.iter().map(|(_, t)| t.as_str()).collect();
        choices.push(s::IMPORT_ADD_AS_NEW);
        choices.push(s::IMPORT_LEAVE_OUT);
        let Some(i) = choose(&self.frame, s::IMPORT_QUESTION_TITLE, &s::import_question_text(&q), &choices, 0, None) else { return };
        let txn = cands.get(i).map(|(id, _)| id.clone());
        let add_new = i == cands.len();
        let account = self.with_budget(|b| b.find_account(q.account_id.as_deref()).map(|a| a.name.clone())).flatten().unwrap_or_default();
        let qid = q.id.clone();
        self.change(&s::undo_import(&account), None, move |b| importer::answer(b, &qid, txn.as_deref(), add_new));
        say(s::IMPORT_ANSWERED);
    }

    /// The review before an import is applied: what the statement says, whether it adds up, and one checkable
    /// line per transaction saying what will happen to it. "Something's wrong" fixes how the file was read.
    fn review_import(&self, parent: &dyn WxWidget, a: &Account, read: Reread, first: Statement, change_columns: Option<Rc<dyn Fn(&Dialog) -> bool>>) -> Option<Review> {
        let mut st = first;
        let (mut unsigned_out, mut day_first) = (st.unsigned_is_out, st.day_first);
        let mut checks: Option<Vec<bool>> = None;
        let mut say_summary = false;
        loop {
            let mut items = self.with_budget(|b| importer::plan(b, a, &st)).unwrap_or_default();
            if let Some(c) = checks.take() {
                for (it, on) in items.iter_mut().filter(|i| i.kind != importer::ImportKind::AlreadyImported).zip(c) {
                    it.include = on;
                }
            }
            let shown: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind != importer::ImportKind::AlreadyImported).collect();
            let summary = s::import_summary(&st);
            let dialog = Dialog::builder(parent, &s::import_title(&a.name)).build();
            let mut rows = FormRows::new(dialog);
            rows.text(&summary);
            rows.text(&s::import_counts(&items));
            let list = CheckListBox::builder(&dialog).with_size(Size::new(640, 260)).build();
            rows.row(s::IMPORT_LIST_LABEL, &list);
        crate::own_voice::watch_checks(&list);
            self.with_budget(|b| {
                for (k, &i) in shown.iter().enumerate() {
                    list.append(&s::import_item_text(b, &items[i]));
                    list.check(k as u32, items[i].include);
                }
            });
            if shown.is_empty() {
                list.append(s::IMPORT_ALL_DONE);
            }
            list.set_selection(0, true);
            let wrong = Button::builder(&dialog).with_label(s::SOMETHING_WRONG_BUTTON).build();
            let import = Button::builder(&dialog).with_id(ID_OK).with_label(s::IMPORT_BUTTON).build();
            let cancel = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CANCEL_BUTTON).build();
            import.set_default();
            dialog.set_escape_id(ID_CANCEL);
            wrong.on_click(move |_| dialog.end_modal(WRONG));
            rows.finish_buttons(&[wrong, import, cancel]);
            start_at(&list);
            if say_summary {
                // Once the window is up again, so the screen reader doesn't talk over it.
                let words = summary.clone();
                wxdragon::call_after(Box::new(move || say(&words)));
            }
            let answer = loop {
                let code = dialog.show_modal();
                if code == ID_OK && !shown.is_empty() && !(0..shown.len()).any(|k| list.is_checked(k as u32)) {
                    problem(&dialog, s::IMPORT_NOTHING_CHECKED);
                    list.set_focus();
                    continue;
                }
                if code == ID_OK && shown.is_empty() {
                    problem(&dialog, s::IMPORT_NOTHING_CHECKED);
                    continue;
                }
                break code;
            };
            let now: Vec<bool> = (0..shown.len()).map(|k| list.is_checked(k as u32)).collect();
            if answer == ID_OK {
                for (k, &i) in shown.iter().enumerate() {
                    items[i].include = now[k];
                }
                dialog.destroy();
                return Some(Review { items, statement: st, unsigned_out, day_first });
            }
            if answer != WRONG {
                dialog.destroy();
                return None;
            }
            // Something's wrong: say what, in plain words, and read the file again that way.
            let mut choices: Vec<&str> = Vec::new();
            let mut actions: Vec<u8> = Vec::new();
            if st.has_unsigned {
                choices.push(s::WRONG_IN_OUT);
                actions.push(0);
            }
            if st.has_numeric_dates {
                choices.push(s::WRONG_DATES);
                actions.push(1);
            }
            if change_columns.is_some() {
                choices.push(s::WRONG_COLUMNS);
                actions.push(2);
            }
            say_summary = false;
            checks = Some(now);
            if choices.is_empty() {
                info(&dialog, s::WRONG_NOTHING_TO_FIX);
            } else if let Some(i) = choose(&dialog, s::SOMETHING_WRONG_TITLE, s::SOMETHING_WRONG_QUESTION, &choices, 0, None) {
                let reread = match actions[i] {
                    0 => {
                        unsigned_out = !unsigned_out;
                        true
                    }
                    1 => {
                        day_first = !day_first;
                        true
                    }
                    _ => change_columns.as_ref().is_some_and(|f| f(&dialog)),
                };
                if reread {
                    match read(unsigned_out, day_first) {
                        Ok(n) => {
                            st = n;
                            checks = None;
                            say_summary = true;
                        }
                        Err(e) => problem(&dialog, &e.0),
                    }
                }
            }
            dialog.destroy();
        }
    }
}

struct Review {
    items: Vec<importer::ImportItem>,
    statement: Statement,
    unsigned_out: bool,
    day_first: bool,
}

/// Which column of a CSV file holds what. Money Grove's best guesses are already chosen; each choice lists
/// the columns with a heading and an example from the file. Saved for the account.
fn csv_columns(parent: &dyn WxWidget, rows: &Rows, guess: &CsvMap) -> Option<CsvMap> {
    let dialog = Dialog::builder(parent, s::CSV_COLUMNS_TITLE).build();
    let mut form = FormRows::new(dialog);
    form.text(s::CSV_COLUMNS_INTRO);
    let starts: Vec<String> = (1..=rows.len().min(25)).map(|i| s::csv_start_row(i, rows.get(i - 1).map(|r| r.as_slice()))).collect();
    let start = Choice::builder(&dialog).with_choices(starts).build();
    form.row(s::CSV_START_LABEL, &start);
    let labels = [s::CSV_DATE_LABEL, s::CSV_DESC_LABEL, s::CSV_AMOUNT_LABEL, s::CSV_OUT_LABEL, s::CSV_IN_LABEL, s::CSV_TYPE_LABEL, s::CSV_MEMO_LABEL, s::CSV_CATEGORY_LABEL];
    let mut boxes: Vec<(StaticText, Choice)> = Vec::new();
    for l in labels {
        let c = Choice::builder(&dialog).with_size(Size::new(420, -1)).build();
        let lab = form.row(l, &c);
        boxes.push((lab, c));
    }
    let comma = CheckBox::builder(&dialog).with_label(s::CSV_COMMA_CHECK).build();
    form.wide(&comma);
    let columns = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let boxes = Rc::new(boxes);
    let rows = Rc::new(rows.clone());

    let update_rows = {
        let boxes = boxes.clone();
        move || {
            let one_column = boxes[2].1.get_selection().is_some_and(|i| i > 0);
            for k in [3, 4] {
                boxes[k].0.show(!one_column);
                boxes[k].1.show(!one_column);
            }
            dialog.layout();
            dialog.fit();
        }
    };
    let fill = {
        let (boxes, rows, update_rows) = (boxes.clone(), rows.clone(), update_rows.clone());
        move |m: &CsvMap| {
            let data_row = start.get_selection().map_or(0, |i| i as usize);
            let heads = if data_row > 0 { rows.get(data_row - 1) } else { None };
            let example = rows.get(data_row);
            let mut names = vec![s::CSV_NONE.to_owned()];
            for i in 0..columns {
                names.push(s::csv_column(i + 1, heads.and_then(|h| h.get(i)).map(String::as_str), example.and_then(|e| e.get(i)).map(String::as_str)));
            }
            let picks = [m.date, m.description, m.amount, m.out, m.r#in, m.kind, m.memo, m.category];
            for (k, (_, c)) in boxes.iter().enumerate() {
                c.clear();
                for n in &names {
                    c.append(n);
                }
                c.set_selection((picks[k] + 1).clamp(0, names.len() as i32 - 1) as u32);
            }
            update_rows();
        }
    };
    let current = {
        let boxes = boxes.clone();
        move || {
            let at = |k: usize| boxes[k].1.get_selection().map_or(-1, |i| i as i32 - 1);
            let one = at(2) >= 0;
            CsvMap {
                header_row: start.get_selection().map_or(-1, |i| i as i32 - 1),
                date: at(0),
                description: at(1),
                amount: at(2),
                out: if one { -1 } else { at(3) },
                r#in: if one { -1 } else { at(4) },
                kind: at(5),
                memo: at(6),
                category: at(7),
                comma_decimal: comma.is_checked(),
                day_first: false,
            }
        }
    };
    start.set_selection((guess.header_row + 1).clamp(0, (rows.len().min(25) as i32 - 1).max(0)) as u32);
    fill(guess);
    comma.set_value(guess.comma_decimal);
    {
        let (fill, current) = (fill.clone(), current.clone());
        start.on_selection_changed(move |_| fill(&current()));
    }
    {
        let update_rows = update_rows.clone();
        boxes[2].1.on_selection_changed(move |_| update_rows());
    }
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::OK_BUTTON);
    form.finish(ok, cancel);
    start_at(&boxes[0].1);
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let m = current();
        if m.date < 0 || (m.amount < 0 && m.out < 0 && m.r#in < 0) {
            problem(&dialog, s::CSV_NEED_COLUMNS);
            boxes[0].1.set_focus();
            continue;
        }
        break Some(m);
    };
    dialog.destroy();
    answer
}
