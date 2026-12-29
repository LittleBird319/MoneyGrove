//! The C# Money Grove's ImportTests and FileImportTests, ported, on the same sample files.

use std::path::PathBuf;

use chrono::NaiveDate;
use moneygrove_core::{
    baskets,
    importer::{self, ImportItem, ImportKind},
    ledger,
    model::*,
    pdf_text::PdfText,
    schedule,
    statement::{self, Statement, StatementLine},
    statement_files::{self as files, CsvMap, FileType},
    txn_editor::{self, KIND_OUT, TxnDraft},
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

fn sample(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples").join(name)
}

fn bytes(name: &str) -> Vec<u8> {
    std::fs::read(sample(name)).unwrap()
}

fn out(b: &mut Budget, acc: &str, payee: &str, amount: Decimal, date: NaiveDate, cat: &str) {
    txn_editor::apply(b, acc, &TxnDraft { kind: KIND_OUT.into(), payee: payee.into(), amount, date, category: cat.into(), ..TxnDraft::default() }, None, true);
}

fn bill(b: &mut Budget, name: &str, kind: &str, amount: Decimal, varies: bool, acc: &str, first: NaiveDate) -> String {
    let mut r = Recurring { name: name.into(), kind: kind.into(), amount, amount_varies: varies, account_id: Some(acc.into()), ..Recurring::default() };
    schedule::start(&mut r, first);
    let id = r.id.clone();
    b.recurring.push(r);
    id
}

fn acct(b: &mut Budget, name: &str, kind: &str, start: Decimal, date: &str) -> String {
    let a = Account { name: name.into(), kind: kind.into(), starting_balance: start, starting_date: date.into(), ..Account::default() };
    let id = a.id.clone();
    b.accounts.push(a);
    id
}

fn account(b: &Budget, id: &str) -> Account {
    b.find_account(Some(id)).unwrap().clone()
}

fn item<'a>(plan: &'a [ImportItem], start: &str) -> &'a ImportItem {
    plan.iter().find(|i| i.line.description.starts_with(start)).unwrap()
}

#[test]
fn pdf_statement_import() {
    schedule::set_today(Some(d(2026, 10, 25)));
    let lines = PdfText::open(&sample("sample-statement.pdf")).unwrap().lines().unwrap();
    assert!(lines.iter().any(|l| l.text().contains("GREEN MOUNTAIN GROCERY")), "PDF text comes out (compressed stream, simple font)");
    let st = statement::read(&lines, None, None).unwrap();
    assert!(st.lines.len() == 8 && st.start_balance == Some(dec!(1000)) && st.end_balance == Some(dec!(1512.30)) && st.adds_up(), "statement read: 8 lines, balances found, it adds up");
    assert!(!st.unsigned_is_out && st.lines[1].amount == dec!(1200) && st.lines[0].amount == dec!(-45.20), "minus means out, no sign means in");
    assert!(st.lines[0].date == d(2026, 10, 2) && st.period.as_deref() == Some("October 2026"), "dates and period");

    let mut b = Budget::default();
    b.fix_up();
    let chk = acct(&mut b, "Everyday Checking", account_types::CHECKING, dec!(1000), "2026-10-01");
    let sav = acct(&mut b, "Savings", account_types::SAVINGS, Decimal::ZERO, "2026-10-01");
    bill(&mut b, "Acme paycheck", rec_kinds::INCOME, dec!(1200), false, &chk, d(2026, 10, 3));
    let water = bill(&mut b, "City water", rec_kinds::BILL, dec!(40), true, &chk, d(2026, 10, 4));
    let rent = bill(&mut b, "Rent", rec_kinds::BILL, dec!(450), false, &chk, d(2026, 10, 15));
    out(&mut b, &chk, "Green Mountain", dec!(45.20), d(2026, 10, 1), "");
    out(&mut b, &chk, "Coffee", dec!(4.50), d(2026, 10, 5), "");
    out(&mut b, &chk, "Coffee", dec!(4.50), d(2026, 10, 6), "");
    // An earlier purchase at the bookshop, in another account, teaches the category.
    out(&mut b, &sav, "Bookshop", dec!(1), d(2026, 10, 2), "Books");

    let mut plan = importer::plan(&b, &account(&b, &chk), &st);
    assert_eq!(item(&plan, "GREEN").kind, ImportKind::Match, "an entry with the same amount a day apart is matched");
    assert!(
        item(&plan, "PAYROLL").kind == ImportKind::PaysBill && item(&plan, "CITY").kind == ImportKind::PaysBill && item(&plan, "RENT").kind == ImportKind::PaysBill,
        "paycheck, a varying bill and rent are matched to what was set up"
    );
    let coffees: Vec<&ImportItem> = plan.iter().filter(|i| i.line.description == "COFFEE CORNER").collect();
    let when = |i: &ImportItem| b.find_txn(i.match_id.as_deref()).unwrap().when();
    assert!(coffees.iter().all(|c| c.kind == ImportKind::Match) && when(coffees[0]) == d(2026, 10, 5) && when(coffees[1]) == d(2026, 10, 6), "two alike purchases each match the entry on their own day");
    assert!(item(&plan, "TRANSFER").kind == ImportKind::Transfer && item(&plan, "TRANSFER").other_id.as_deref() == Some(sav.as_str()), "a transfer to savings is recognized");
    assert!(item(&plan, "BOOKSHOP").kind == ImportKind::New && item(&plan, "BOOKSHOP").category == "Books", "a new payee gets the category used for it before");

    importer::apply(&mut b, &chk, &mut plan);
    let c = account(&b, &chk);
    assert!(ledger::total(&b, &c) == dec!(1512.30) && ledger::cleared(&b, &c) == dec!(1512.30), "after the import the account matches the statement, all cleared");
    assert_eq!(ledger::total(&b, &account(&b, &sav)), dec!(99), "the transfer reached savings once");
    assert!(
        schedule::scheduled(b.find_recurring(Some(&rent)).unwrap()) == d(2026, 11, 15)
            && b.transactions.iter().any(|t| t.recurring_id.as_deref() == Some(water.as_str()) && t.amount == dec!(-38.60)),
        "bills are marked paid with the statement's amounts"
    );
    assert!(importer::plan(&b, &account(&b, &chk), &st).iter().all(|i| i.kind == ImportKind::AlreadyImported), "importing the same statement again skips every line");

    // Two possible entries on the same day: asked about, not guessed.
    let mut b2 = Budget::default();
    b2.fix_up();
    let c2 = acct(&mut b2, "Checking", account_types::CHECKING, dec!(1000), "2026-10-01");
    out(&mut b2, &c2, "Coffee", dec!(4.50), d(2026, 10, 5), "");
    out(&mut b2, &c2, "Coffee shop", dec!(4.50), d(2026, 10, 5), "");
    let mut p2 = importer::plan(&b2, &account(&b2, &c2), &st);
    let first = p2.iter().find(|i| i.line.description == "COFFEE CORNER").unwrap();
    assert!(first.kind == ImportKind::Ambiguous && first.candidates.len() == 2, "two possible matches go to a question");
    importer::apply(&mut b2, &c2, &mut p2);
    assert!(b2.import_questions.len() == 1 && ledger::attention(&b2).iter().any(|x| x.import_question_id.is_some()), "the question shows in Needs attention");
    let q = b2.import_questions[0].clone();
    importer::answer(&mut b2, &q.id, Some(&q.candidate_ids[1]), false);
    let chosen = b2.find_txn(Some(&q.candidate_ids[1])).unwrap();
    assert!(b2.import_questions.is_empty() && chosen.cleared && chosen.import_key.is_some(), "answering clears the chosen entry");
    assert!(importer::plan(&b2, &account(&b2, &c2), &st).iter().all(|i| i.kind == ImportKind::AlreadyImported), "and the line isn't imported again");

    // The starting balance already counts what came before it.
    let mut b3 = Budget::default();
    b3.fix_up();
    let c3 = acct(&mut b3, "Checking", account_types::CHECKING, dec!(1512.30), "2026-10-10");
    let p3 = importer::plan(&b3, &account(&b3, &c3), &st);
    let before: Vec<&ImportItem> = p3.iter().filter(|i| i.kind == ImportKind::BeforeStart).collect();
    assert!(before.len() == 6 && before.iter().all(|i| !i.include), "lines before the starting date are left out to start with");

    assert!(importer::similar("DoorDash DD *DoorDash Hannaford", "Hannaford groceries") && !importer::similar("Pe3 Hlp Brattleboro VT", "Rent"), "telling payees apart");
    assert!(
        statement::parse_money("+ $2,878.20") == Some((dec!(2878.20), 1)) && statement::parse_money("(12.40)") == Some((dec!(12.40), -1)) && statement::parse_money("5.00 CR") == Some((dec!(5), 1)),
        "reading amounts and their signs"
    );
}

fn csv(name: &str, a: Option<&Account>) -> Statement {
    let rows = files::csv_rows(&files::text(&bytes(name)));
    let map = files::guess(&rows);
    files::read_csv(&rows, &map, files::guess_unsigned_is_out(&rows, &map, a), map.day_first).unwrap()
}

fn sum(s: &Statement) -> Decimal {
    s.lines.iter().map(|l| l.amount).sum()
}

#[test]
fn file_imports() {
    schedule::set_today(Some(d(2026, 11, 2)));
    assert!(
        files::detect("x.ofx", &bytes("bank-sgml.ofx")) == FileType::Ofx
            && files::detect("x.qfx", &bytes("card-xml.qfx")) == FileType::Ofx
            && files::detect("x.qif", &bytes("bank.qif")) == FileType::Qif
            && files::detect("x.csv", &bytes("amex-card.csv")) == FileType::Csv,
        "file types are told apart by their contents"
    );
    let ofx = files::read_ofx(&files::text(&bytes("bank-sgml.ofx"))).unwrap();
    assert!(ofx.lines.len() == 8 && sum(&ofx) == dec!(512.30) && ofx.end_balance == Some(dec!(1512.30)) && ofx.lines[0].id.as_deref() == Some("2026100201"), "OFX: 8 lines, ids, ending balance");
    assert!(
        ofx.lines[2].details.starts_with("Check 1042") && ofx.lines[7].description == "BOOKSHOP & CAFE" && ofx.lines[0].date == d(2026, 10, 2) && ofx.period.as_deref() == Some("October 2026"),
        "OFX check numbers, escaped characters, dates, period"
    );
    let qfx = files::read_ofx(&files::text(&bytes("card-xml.qfx"))).unwrap();
    assert!(qfx.lines.len() == 3 && sum(&qfx) == dec!(166.63) && qfx.end_balance == Some(dec!(-266.53)) && qfx.lines[1].description == "GAS STATION 55", "QFX for a card");

    let qif = files::read_qif(&files::text(&bytes("bank.qif")), None).unwrap();
    assert!(qif.lines.len() == 5 && sum(&qif) == dec!(971.30) && qif.lines[0].date == d(2026, 10, 2) && qif.lines[0].category.as_deref() == Some("Food: Groceries"), "QIF: dates like 10/ 2'26, categories");
    assert!(
        qif.lines[3].transfer_account_name.as_deref() == Some("Savings") && qif.lines[2].details.starts_with("Check 1042") && qif.lines[4].details == "A birthday present",
        "QIF: transfers, check numbers, memos"
    );

    let chase = csv("chase-checking.csv", None);
    assert!(chase.lines.len() == 8 && sum(&chase) == dec!(512.30) && chase.lines.iter().any(|l| l.description == "PAYROLL ACME CO" && l.amount == dec!(1200)), "CSV like Chase");
    let bofa = csv("bofa-checking.csv", None);
    assert!(bofa.lines.len() == 6 && sum(&bofa) == dec!(512.30) && bofa.lines[1].amount == dec!(1200), "CSV like Bank of America");
    let cap = csv("capitalone-card.csv", None);
    assert!(
        cap.lines.len() == 4 && sum(&cap) == dec!(121.73) && cap.lines[2].amount == dec!(-44.90) && cap.lines[3].category.as_deref() == Some("Payment/Credit") && cap.lines[0].date == d(2026, 10, 2),
        "CSV like Capital One"
    );
    let wf = csv("wellsfargo-checking.csv", None);
    assert!(wf.lines.len() == 4 && sum(&wf) == dec!(659.90) && wf.lines[3].description == "BOOKSHOP" && wf.lines[0].date == d(2026, 10, 2), "CSV like Wells Fargo: no headings");
    let eu = csv("european-semicolon.csv", None);
    assert!(eu.lines.len() == 4 && sum(&eu) == dec!(659.90) && eu.lines[0].date == d(2026, 10, 2) && eu.lines[1].amount == dec!(1200), "CSV with semicolons, day-first dates, decimal commas");
    let card = Account { name: "Amex".into(), kind: account_types::CREDIT_CARD.into(), ..Account::default() };
    let amex = csv("amex-card.csv", Some(&card));
    assert!(amex.lines.len() == 4 && amex.lines[2].amount == dec!(-44.90) && amex.lines[3].amount == dec!(250), "CSV like Amex: plain amounts on a card are charges");

    // OFX ids keep a second import from adding anything, and a QIF transfer goes to the account it names.
    let mut b = Budget::default();
    b.fix_up();
    let chk = acct(&mut b, "Checking", account_types::CHECKING, dec!(1000), "2026-10-01");
    acct(&mut b, "Savings", account_types::SAVINGS, Decimal::ZERO, "2026-10-01");
    let mut p1 = importer::plan(&b, &account(&b, &chk), &ofx);
    importer::apply(&mut b, &chk, &mut p1);
    assert!(
        ledger::total(&b, &account(&b, &chk)) == dec!(1512.30) && p1.iter().find(|i| i.line.description == "TRANSFER TO SAVINGS").unwrap().kind == ImportKind::Transfer,
        "OFX import: the account ends where the bank says"
    );
    assert!(importer::plan(&b, &account(&b, &chk), &ofx).iter().all(|i| i.kind == ImportKind::AlreadyImported), "the bank's ids stop the same file coming in twice");
    let mut b2 = Budget::default();
    b2.fix_up();
    let c2 = acct(&mut b2, "Checking", account_types::CHECKING, Decimal::ZERO, "2026-10-01");
    let s2 = acct(&mut b2, "Savings", account_types::SAVINGS, Decimal::ZERO, "2026-10-01");
    let mut p2 = importer::plan(&b2, &account(&b2, &c2), &qif);
    assert!(p2[3].kind == ImportKind::Transfer && p2[3].other_id.as_deref() == Some(s2.as_str()) && p2[0].category == "Food: Groceries", "QIF import: [Savings] is a transfer, the file's category used");
    importer::apply(&mut b2, &c2, &mut p2);
    assert!(ledger::total(&b2, &account(&b2, &s2)) == dec!(100) && baskets::find(&b2, "Food: Groceries").is_some(), "the transfer reached savings, and the category was added");

    let ca = account(&b2, &c2);
    assert!(
        importer::transfer_account(&b2, &ca, &StatementLine { description: "ONLINE TRANSFER TO SAVINGS".into(), ..Default::default() }).map(|a| a.id.clone()) == Some(s2.clone())
            && importer::transfer_account(&b2, &ca, &StatementLine { description: "PAYMENT TO JOHN".into(), ..Default::default() }).is_none(),
        "a transfer named in the middle of a description"
    );
    let map = files::guess(&files::csv_rows(&files::text(&bytes("capitalone-card.csv"))));
    let back = CsvMap::parse(&map.to_string()).unwrap();
    assert!(back.date == map.date && back.out == map.out && back.r#in == map.r#in && back.category == map.category, "the columns chosen are saved and read back");
    assert!(
        files::money("(12.40)", false) == Some(dec!(-12.40))
            && files::money("1.234,56", true) == Some(dec!(1234.56))
            && files::money("$1,200.00", false) == Some(dec!(1200))
            && files::money("5.00 DR", false) == Some(dec!(-5))
            && files::money("abc", false).is_none(),
        "money written loosely"
    );
    // Money Talks (APH) data files: settings in braces, then QIF-style records.
    let mt_text = files::text(&bytes("money-talks.mtf"));
    assert_eq!(files::detect("x.dat", &bytes("money-talks.mtf")), FileType::Mtf, "a Money Talks file is recognized by what's inside");
    let info = files::mtf_header(&mt_text);
    assert!(info.start_balance == dec!(500) && info.min_balance == dec!(25) && info.institution.as_deref() == Some("Sample Bank"), "its starting balance, minimum balance and bank");
    let mt = files::read_mtf(&mt_text, None).unwrap();
    assert!(mt.lines.len() == 5 && mt.start_balance == Some(dec!(500)) && sum(&mt) == dec!(1070.25) && mt.lines[1].amount == dec!(1250), "its transactions and amounts");
    assert!(
        mt.lines[0].details == "dining: lunch with a friend" && mt.lines[0].category.as_deref() == Some("Dining: cafe") && mt.lines[4].details.starts_with("Check 1042"),
        "its type word kept with the memo, categories, and check numbers"
    );
    assert!(mt.lines.iter().filter(|l| l.not_cleared).count() == 2 && !mt.lines[0].not_cleared, "what isn't cleared in Money Talks comes in not cleared");
    let mut b3 = Budget::default();
    b3.fix_up();
    let sav_late = acct(&mut b3, "Savings", account_types::SAVINGS, Decimal::ZERO, "2026-10-15");
    let from_mt = Account { name: "From Money Talks".into(), starting_balance: info.start_balance, buffer: info.min_balance, starting_date: "2026-10-01".into(), ..Account::default() };
    let mut p3 = importer::plan(&b3, &from_mt, &mt);
    assert_eq!(p3[2].kind, ImportKind::New, "a transfer to an account that hadn't started yet comes in as an ordinary transaction");
    let fid = from_mt.id.clone();
    b3.accounts.push(from_mt);
    importer::apply(&mut b3, &fid, &mut p3);
    let f = account(&b3, &fid);
    assert!(
        ledger::total(&b3, &f) == dec!(1570.25) && ledger::cleared(&b3, &f) == dec!(1637.50) && ledger::total(&b3, &account(&b3, &sav_late)) == Decimal::ZERO,
        "a new account from Money Talks ends where the file does"
    );
}
