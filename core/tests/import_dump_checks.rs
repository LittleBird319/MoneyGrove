//! Reads every file in /tmp/mgoracle/imp (sample statements in many layouts) the way the C# Money Grove's
//! ImpDump does, and writes the same report to /tmp/mgoracle/imp_rs.txt, to compare word for word. Skipped
//! when the folder isn't there.

use std::fmt::Write;

use chrono::NaiveDate;
use moneygrove_core::{
    importer, ledger,
    model::*,
    pdf_text::{PdfText, ReadError},
    schedule,
    statement::{self, Statement},
    statement_files::{self as files, FileType},
    txn_editor::{self, KIND_OUT, TxnDraft},
};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;

fn f(v: f64) -> String {
    format!("{v:.3}")
}
fn m(v: Decimal) -> String {
    format!("{:.2}", v.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero))
}
fn mo(v: Option<Decimal>) -> String {
    v.map_or("none".into(), m)
}
fn b(x: bool) -> &'static str {
    if x { "1" } else { "0" }
}
fn d(y: i32, mo: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, mo, dd).unwrap()
}

fn dump(sb: &mut String, st: &Statement) {
    writeln!(
        sb,
        "S {}|{}|{}|{}|{}{}{}{}{}{}",
        st.file_kind,
        st.period.as_deref().unwrap_or("none"),
        mo(st.start_balance),
        mo(st.end_balance),
        b(st.unsigned_is_out),
        b(st.day_first),
        b(st.has_numeric_dates),
        b(st.has_signed),
        b(st.has_unsigned),
        b(st.adds_up())
    )
    .unwrap();
    for l in &st.lines {
        writeln!(
            sb,
            "  {}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            l.date.format("%Y-%m-%d"),
            l.description,
            l.details,
            m(l.amount),
            b(l.pending),
            l.page,
            b(l.is_fee),
            l.id.as_deref().unwrap_or("-"),
            l.category.as_deref().unwrap_or("-"),
            l.transfer_account_name.as_deref().unwrap_or("-"),
            b(l.not_cleared)
        )
        .unwrap();
    }
}

fn make() -> (Budget, String, String, String) {
    let mut bu = Budget::default();
    bu.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(1000), starting_date: "2026-09-01".into(), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_date: "2026-09-01".into(), ..Account::default() };
    let visa = Account { name: "Visa card".into(), kind: account_types::CREDIT_CARD.into(), starting_date: "2026-10-03".into(), ..Account::default() };
    let ids = (chk.id.clone(), sav.id.clone(), visa.id.clone());
    bu.accounts.extend([chk, sav, visa]);
    for (name, kind, amount, varies, first) in [
        ("Acme payroll", rec_kinds::INCOME, dec!(1200), false, d(2026, 10, 3)),
        ("City water", rec_kinds::BILL, dec!(40), true, d(2026, 10, 4)),
        ("Rent", rec_kinds::BILL, dec!(450), false, d(2026, 10, 15)),
    ] {
        let mut r = Recurring { name: name.into(), kind: kind.into(), amount, amount_varies: varies, account_id: Some(ids.0.clone()), ..Recurring::default() };
        schedule::start(&mut r, first);
        bu.recurring.push(r);
    }
    for (acc, payee, amount, date, cat) in [
        (&ids.0, "Coffee", dec!(4.50), d(2026, 10, 2), ""),
        (&ids.0, "Coffee shop", dec!(4.50), d(2026, 10, 2), ""),
        (&ids.0, "Green Mountain", dec!(45.20), d(2026, 10, 1), ""),
        (&ids.1, "Shell oil 5521", dec!(1), d(2026, 9, 2), "Gas"),
    ] {
        txn_editor::apply(&mut bu, acc, &TxnDraft { kind: KIND_OUT.into(), payee: payee.into(), amount, date, category: cat.into(), ..TxnDraft::default() }, None, true);
    }
    (bu, ids.0, ids.1, ids.2)
}

fn plan(sb: &mut String, st: &Statement) {
    let (mut bu, chk, sav, visa) = make();
    let acc = bu.find_account(Some(&chk)).unwrap().clone();
    let mut p = importer::plan(&bu, &acc, st);
    for it in &p {
        let mt = it.match_id.as_deref().and_then(|id| bu.find_txn(Some(id))).map_or("-".into(), |t| format!("{}@{}", t.payee, t.date));
        let bill = it.bill_id.as_deref().and_then(|id| bu.find_recurring(Some(id))).map_or("-".into(), |r| r.name.clone());
        let other = it.other_id.as_deref().and_then(|id| bu.find_account(Some(id))).map_or("-".into(), |a| a.name.clone());
        writeln!(sb, "  P {:?}|{}|{}|{}|{}|{}|{}|{}", it.kind, it.key, b(it.include), mt, bill, other, it.candidates.len(), it.category).unwrap();
    }
    let r = importer::apply(&mut bu, &chk, &mut p);
    let a = |id: &str| bu.find_account(Some(id)).unwrap().clone();
    let cats: Vec<String> = bu.transactions.iter().filter(|t| t.account_id.as_deref() == Some(chk.as_str())).map(|t| t.category.clone()).collect();
    writeln!(
        sb,
        "  R {},{},{},{},{},{},{} chk {}/{} sav {} visa {} cats {} src {}",
        r.cleared,
        r.added,
        r.bills_paid,
        r.transfers,
        r.questions,
        r.already_imported,
        r.left,
        m(ledger::total(&bu, &a(&chk))),
        m(ledger::cleared(&bu, &a(&chk))),
        m(ledger::total(&bu, &a(&sav))),
        m(ledger::total(&bu, &a(&visa))),
        cats.join(","),
        a(&chk).data_source
    )
    .unwrap();
    let again = importer::plan(&bu, &a(&chk), st);
    writeln!(sb, "  again {}", again.iter().map(|i| format!("{:?}", i.kind)[..3].to_owned()).collect::<Vec<_>>().join(",")).unwrap();
}

fn attempt(sb: &mut String, r: Result<Statement, ReadError>, with_plan: bool) {
    match r {
        Ok(st) => {
            dump(sb, &st);
            if with_plan {
                plan(sb, &st);
            }
        }
        Err(e) => writeln!(sb, "ERR {}", e.0).unwrap(),
    }
}

#[test]
fn imports_match_the_csharp() {
    let dir = std::path::Path::new("/tmp/mgoracle/imp");
    if !dir.exists() {
        return;
    }
    schedule::set_today(Some(d(2026, 11, 2)));
    let mut sb = String::new();
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    for name in names {
        let path = dir.join(&name);
        let data = std::fs::read(&path).unwrap();
        let kind = files::detect(path.to_str().unwrap(), &data);
        writeln!(sb, "== {name} {kind:?}").unwrap();
        if kind == FileType::Pdf {
            let lines = match PdfText::new(data).and_then(|p| p.lines()) {
                Ok(l) => l,
                Err(e) => {
                    writeln!(sb, "ERR {}", e.0).unwrap();
                    continue;
                }
            };
            for l in &lines {
                let cells: Vec<String> = l.cells.iter().map(|c| format!("{}@{}-{}", c.text, f(c.x), f(c.end_x))).collect();
                writeln!(sb, "L {}|{}|{}", l.page, f(l.y), cells.join("|")).unwrap();
            }
            attempt(&mut sb, statement::read(&lines, None, None), true);
            attempt(&mut sb, statement::read(&lines, Some(true), Some(true)), false);
            attempt(&mut sb, statement::read(&lines, Some(false), Some(false)), false);
            continue;
        }
        let text = files::text(&data);
        let units: Vec<u16> = text.encode_utf16().collect();
        writeln!(sb, "T {} {}", units.len(), units.first().map_or("-".into(), |u| u.to_string())).unwrap();
        match kind {
            FileType::Ofx => attempt(&mut sb, files::read_ofx(&text), true),
            FileType::Qif => {
                attempt(&mut sb, files::read_qif(&text, None), true);
                attempt(&mut sb, files::read_qif(&text, Some(true)), false);
            }
            FileType::Mtf => {
                let h = files::mtf_header(&text);
                writeln!(sb, "H {}|{}|{}", m(h.start_balance), m(h.min_balance), h.institution.as_deref().unwrap_or("-")).unwrap();
                attempt(&mut sb, files::read_mtf(&text, None), true);
            }
            _ => {
                let rows = files::csv_rows(&text);
                for r in &rows {
                    writeln!(sb, "r {}", r.join("|")).unwrap();
                }
                let map = files::guess(&rows);
                writeln!(sb, "G {}|{}|{}|{}", map, b(map.day_first), b(files::confident(&rows, &map)), b(map.fits(&rows))).unwrap();
                let card = Account { name: "Card".into(), kind: account_types::CREDIT_CARD.into(), ..Account::default() };
                writeln!(sb, "U {}{}", b(files::guess_unsigned_is_out(&rows, &map, None)), b(files::guess_unsigned_is_out(&rows, &map, Some(&card)))).unwrap();
                attempt(&mut sb, files::read_csv(&rows, &map, files::guess_unsigned_is_out(&rows, &map, None), map.day_first), true);
                attempt(&mut sb, files::read_csv(&rows, &map, true, !map.day_first), false);
            }
        }
    }
    for t in ["(12.40)", "1.234,56", "$1,200.00", "5.00 DR", "abc", "12.40-", "-(3.00)", "+7", " 1 200,50 ", "−9.10", "3.10CR", "", "1.2.3", "€5", "£0.50"] {
        writeln!(sb, "money {t} = {} / {}", mo(files::money(t, false)), mo(files::money(t, true))).unwrap();
    }
    for t in ["10/2/26", "13/04/2026", "Oct 2", "October 2nd, 2026", "2 Oct", "2026-10-02", "10-02", "31/31", "02.10", "Feb 30", "1/13", "12/25", "10/ 2'26"] {
        let s1 = statement::try_parse_date(t, false, 2027, 1).map_or("no".into(), |(dd, a)| format!("{}{}", dd.format("%Y-%m-%d"), b(a)));
        let s2 = statement::try_parse_date(t, true, 0, 0).map_or("no".into(), |(dd, a)| format!("{}{}", dd.format("%Y-%m-%d"), b(a)));
        let (pm, sign) = statement::parse_money(t).map_or((None, 0), |(v, s)| (Some(v), s));
        writeln!(sb, "date {t} = {s1} / {s2} money {} {sign}", mo(pm)).unwrap();
    }
    for (a, c) in [("NETFLIX.COM", "Netflix"), ("AMZN Mktp US*2K3", "Amazon"), ("SQ *JOES PIZZA", "Joe's Pizza"), ("ACH DEPOSIT ACME", "Acme payroll"), ("Café Olé", "cafe ole")] {
        writeln!(sb, "similar {a} ~ {c} = {} {}", b(importer::similar(a, c)), importer::words(a).join(",")).unwrap();
    }
    std::fs::write("/tmp/mgoracle/imp_rs.txt", sb).unwrap();
}
