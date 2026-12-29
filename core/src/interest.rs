//! Interest on credit cards and loans. When you pay a card or loan, you can say how much of the payment went
//! to interest. The whole payment still leaves checking; on the card, Money Grove records the payment and an
//! interest charge linked to it, in the Interest category.

use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};

use crate::{
    baskets, ledger,
    model::{txn_kinds, Account, Budget, Txn},
    s, serde_util::eq_ci, txn_editor,
};

pub const CATEGORY: &str = "Interest";

fn is_payment(b: &Budget, x: &Txn) -> bool {
    b.find_account(x.account_id.as_deref()).is_some_and(|a| a.is_credit() && x.amount > Decimal::ZERO && x.kind != txn_kinds::REFUND)
}

/// The side of a transaction that's a payment to a card or loan.
pub fn payment_side<'a>(b: &'a Budget, t: &'a Txn) -> Option<&'a Txn> {
    if is_payment(b, t) {
        return Some(t);
    }
    b.find_txn(t.link_id.as_deref()).filter(|p| is_payment(b, p))
}

/// Would a draft from this account be a payment to a card or loan? (For showing the interest box.)
pub fn is_payment_draft(account: Option<&Account>, kind: &str, other: Option<&Account>) -> bool {
    let Some(a) = account else { return false };
    match kind {
        txn_editor::KIND_IN | txn_editor::KIND_TRANSFER_IN => a.is_credit(),
        txn_editor::KIND_TRANSFER_OUT => other.is_some_and(Account::is_credit),
        _ => false,
    }
}

/// The interest charge entered with a payment, if any.
pub fn charge_for<'a>(b: &'a Budget, payment: &Txn) -> Option<&'a Txn> {
    b.transactions.iter().find(|x| x.interest_of.as_deref() == Some(payment.id.as_str()))
}

/// Keeps a payment's interest charge in step with what was typed.
pub fn sync(b: &mut Budget, saved_id: &str, interest: Decimal) {
    let Some(saved) = b.find_txn(Some(saved_id)).cloned() else { return };
    let payment = payment_side(b, &saved).cloned();
    let mine: Vec<String> = b
        .transactions
        .iter()
        .filter(|x| x.interest_of.as_deref().is_some_and(|of| of == saved.id || saved.link_id.as_deref() == Some(of)))
        .map(|x| x.id.clone())
        .collect();
    let Some(payment) = payment.filter(|_| interest > Decimal::ZERO) else {
        b.transactions.retain(|x| !mine.contains(&x.id));
        return;
    };
    let stale: Vec<String> = mine.iter().filter(|id| b.find_txn(Some(id)).is_some_and(|x| x.interest_of.as_deref() != Some(payment.id.as_str()))).cloned().collect();
    b.transactions.retain(|x| !stale.contains(&x.id));
    let charge_id = match charge_for(b, &payment) {
        Some(c) => c.id.clone(),
        None => {
            baskets::ensure(b, CATEGORY);
            let c = Txn {
                account_id: payment.account_id.clone(),
                payee: s::INTEREST_PAYEE.into(),
                category: CATEGORY.into(),
                kind: txn_kinds::MONEY_OUT.into(),
                interest_of: Some(payment.id.clone()),
                ..Txn::default()
            };
            let id = c.id.clone();
            b.transactions.push(c);
            id
        }
    };
    let c = b.find_txn_mut(&charge_id).expect("there");
    c.account_id = payment.account_id.clone();
    c.amount = -interest.abs();
    c.date = payment.date.clone();
}

/// Adds interest to a payment made another way (marking a bill paid).
pub fn add_to(b: &mut Budget, made_by_paying: &str, interest: Decimal) {
    if interest > Decimal::ZERO {
        sync(b, made_by_paying, interest);
    }
}

/// Does a statement line look like an interest charge?
pub fn looks_like_interest(text: &str) -> bool {
    let s = text.to_lowercase();
    s.contains("interest") || s.contains("finance charge")
}

/// How far apart a statement's interest line and the interest you typed can be.
pub const MATCH_DAYS: i64 = 45;

/// What to fill the interest box with for a new payment.
pub fn suggested(b: &Budget, debt: Option<&Account>, when: NaiveDate) -> Decimal {
    let Some(debt) = debt.filter(|d| d.is_credit() && d.has_interest()) else { return Decimal::ZERO };
    let already = b.transactions.iter().any(|t| {
        t.in_account(&debt.id)
            && t.amount < Decimal::ZERO
            && t.when().year() == when.year()
            && t.when().month() == when.month()
            && (t.interest_of.is_some() || eq_ci(&t.category, CATEGORY) || looks_like_interest(&t.payee))
    });
    if already { Decimal::ZERO } else { estimate(b, Some(debt)) }
}

/// A month's interest estimate, from the account's monthly amount or yearly rate (0 when not known).
pub fn estimate(b: &Budget, a: Option<&Account>) -> Decimal {
    let Some(a) = a.filter(|a| a.is_credit()) else { return Decimal::ZERO };
    if a.interest_monthly > Decimal::ZERO {
        return a.interest_monthly;
    }
    if a.interest_rate <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    let owed = -ledger::total(b, a);
    if owed <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    (owed * a.interest_rate / Decimal::from(100) / Decimal::from(12)).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}
