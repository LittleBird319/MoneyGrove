//! The garden: where things go, what it says, and that it draws. Also writes the picture to look at.

use chrono::NaiveDate;
use moneygrove_core::{
    garden::{self, Colors, Options},
    model::*,
    schedule,
    txn_editor::{self, KIND_IN, KIND_OUT, TxnDraft},
};
use rust_decimal_macros::dec;

fn sample() -> Budget {
    let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
    schedule::set_today(Some(today));
    let mut b = Budget::default();
    b.fix_up();
    let mut add = |name: &str, kind: &str, start| {
        let a = Account { name: name.into(), kind: kind.into(), starting_balance: start, starting_date: "2026-12-01".into(), ..Account::default() };
        let id = a.id.clone();
        b.accounts.push(a);
        id
    };
    let chk = add("Checking", account_types::CHECKING, dec!(900));
    let sav = add("Savings", account_types::SAVINGS, dec!(1200));
    let card = add("Visa", account_types::CREDIT_CARD, dec!(0));
    let _loan = add("Car loan", account_types::LOAN, dec!(-3000));
    let d = |kind: &str, payee: &str, amount, cat: &str| TxnDraft { kind: kind.into(), payee: payee.into(), amount, category: cat.into(), date: today, ..TxnDraft::default() };
    txn_editor::apply(&mut b, &chk, &d(KIND_OUT, "Market", dec!(120), "Groceries"), None, true);
    txn_editor::apply(&mut b, &chk, &d(KIND_OUT, "Power", dec!(80), "Utilities"), None, true);
    txn_editor::apply(&mut b, &card, &d(KIND_OUT, "Pet store", dec!(45), "Pets"), None, true);
    txn_editor::apply(&mut b, &sav, &d(KIND_IN, "Interest", dec!(5), ""), None, true);
    b
}

#[test]
fn garden_draws() {
    let b = sample();
    let opts = Options { colors: Colors::Light, numbers_only: false, bird_off: false, save_trouble: true };
    let scene = garden::layout(&b, &opts, 300.0);
    assert!(scene.spots.len() >= 5, "accounts and baskets have places: {:?}", scene.spots.keys().collect::<Vec<_>>());
    assert!(scene.spots.contains_key("b:groceries"));
    let said = garden::describe(&b, Some((false, Some("Pip"))), false);
    assert!(said.contains("Groceries") && said.contains("Savings"), "{said}");
    assert!(!said.contains("1 fruits"), "one fruit, never one fruits: {said}");
    let k = 2.0;
    let (w, h) = ((scene.width * k).ceil() as u32, (scene.height * k).ceil() as u32);
    for (name, colors) in [("light", Colors::Light), ("dark", Colors::Dark)] {
        let scene = garden::layout(&b, &Options { colors, ..opts.clone() }, 300.0);
        let mut pm = scene.render(k, w, h).expect("a picture");
        let trip = scene.trip(None, None, Some("Groceries"), false);
        let at = scene.bird_at(Some(&trip), 0.5, false);
        scene.draw_bird(&mut pm, k, at, garden::flap(0.2), Some(false));
        let fonts = garden::Fonts::load(&[("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf")]).expect("fonts");
        scene.draw_labels(&mut pm, &fonts, k);
        scene.draw_trip_label(&mut pm, &fonts, k, "Groceries", scene.bird_at(Some(&trip), 1.0, false));
        let rest = scene.bird_at(None, 1.0, true);
        scene.draw_bird(&mut pm, k, rest, 0.0, None);
        let data = garden::rgba(&pm);
        assert_eq!(data.len(), (w * h * 4) as usize);
        std::fs::write(format!("/tmp/garden-{name}.rgba"), &data).unwrap();
        std::fs::write(format!("/tmp/garden-{name}.txt"), format!("{w} {h}\n{}", scene.labels.iter().map(|l| format!("{}|{}|{}|{}|{}|{}", l.text, l.x, l.y, l.w, l.bold, l.backed)).collect::<Vec<_>>().join("\n"))).unwrap();
    }
}
