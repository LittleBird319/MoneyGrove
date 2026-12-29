//! Entering or changing a transaction, and putting it into the budget.

use chrono::{Local, NaiveDate};
use rust_decimal::Decimal;

use crate::{
    baskets, interest, ledger,
    model::{date_text, stamp, txn_kinds, Budget, Txn},
    s, schedule,
};

pub const KIND_OUT: &str = "out";
pub const KIND_IN: &str = "in";
pub const KIND_TRANSFER_OUT: &str = "transfer out";
pub const KIND_TRANSFER_IN: &str = "transfer in";
pub const KIND_REFUND: &str = "refund";
pub const KINDS: [&str; 5] = [KIND_OUT, KIND_IN, KIND_TRANSFER_OUT, KIND_TRANSFER_IN, KIND_REFUND];

/// What the user filled in, before it is put into the budget.
#[derive(Debug, Clone)]
pub struct TxnDraft {
    pub kind: String,
    pub payee: String,
    /// Always positive here.
    pub amount: Decimal,
    pub date: NaiveDate,
    pub category: String,
    pub memo: String,
    /// The picture chosen for it; None: chosen from the payee and category.
    pub icon: Option<String>,
    /// For a payment to a card or loan: how much of it went to interest (0: none).
    pub interest: Decimal,
    pub interest_set: bool,
    pub sound_played: bool,
    pub open_repeat: bool,
    pub cleared: bool,
    pub other_account_id: Option<String>,
    /// The user said this repeats; a bill or income is set up from it after saving.
    pub repeats: bool,
}

impl Default for TxnDraft {
    fn default() -> Self {
        TxnDraft {
            kind: KIND_OUT.into(),
            payee: String::new(),
            amount: Decimal::ZERO,
            date: schedule::today(),
            category: String::new(),
            memo: String::new(),
            icon: None,
            interest: Decimal::ZERO,
            interest_set: false,
            sound_played: false,
            open_repeat: false,
            cleared: false,
            other_account_id: None,
            repeats: false,
        }
    }
}

impl TxnDraft {
    pub fn is_transfer(&self) -> bool {
        self.kind == KIND_TRANSFER_OUT || self.kind == KIND_TRANSFER_IN
    }

    pub fn signed(&self) -> Decimal {
        if self.kind == KIND_OUT || self.kind == KIND_TRANSFER_OUT { -self.amount } else { self.amount }
    }

    pub fn from(b: &Budget, t: &Txn) -> TxnDraft {
        let mut d = TxnDraft {
            payee: t.payee.clone(),
            amount: t.amount.abs(),
            date: t.when(),
            category: t.category.clone(),
            memo: t.memo.clone(),
            cleared: t.cleared,
            icon: t.icon.clone(),
            ..TxnDraft::default()
        };
        if t.is_transfer() {
            d.kind = if t.amount < Decimal::ZERO { KIND_TRANSFER_OUT.into() } else { KIND_TRANSFER_IN.into() };
            d.other_account_id = b.find_txn(t.link_id.as_deref()).and_then(|p| p.account_id.clone());
        } else if t.kind == txn_kinds::REFUND {
            d.kind = KIND_REFUND.into();
        } else {
            d.kind = if t.amount < Decimal::ZERO { KIND_OUT.into() } else { KIND_IN.into() };
        }
        if let Some(paid) = interest::payment_side(b, t)
            && let Some(charge) = interest::charge_for(b, paid)
        {
            d.interest = -charge.amount;
        }
        d
    }
}

/// The account money leaves, and the transaction it replaces there, for the overdraw check.
pub fn check(b: &Budget, account_id: &str, d: &TxnDraft, existing: Option<&Txn>) -> Option<ledger::OverdrawInfo> {
    if d.kind == KIND_TRANSFER_IN {
        let from = b.find_account(d.other_account_id.as_deref())?;
        let partner = existing.and_then(|e| b.find_txn(e.link_id.as_deref())).filter(|p| p.in_account(&from.id));
        return ledger::check_overdraw(b, from, -d.amount, partner, Some(d.date));
    }
    let account = b.find_account(Some(account_id))?;
    ledger::check_overdraw(b, account, d.signed(), existing, Some(d.date))
}

/// Puts the draft into the budget. For a transfer, the other side is kept in step when change_both is true.
/// Returns the transaction's id.
pub fn apply(b: &mut Budget, account_id: &str, d: &TxnDraft, existing_id: Option<&str>, change_both: bool) -> String {
    let id = match existing_id.filter(|id| b.find_txn(Some(id)).is_some()) {
        Some(id) => id.to_owned(),
        None => {
            let t = Txn { account_id: Some(account_id.to_owned()), ..Txn::default() };
            let id = t.id.clone();
            b.transactions.push(t);
            id
        }
    };
    let (was_transfer, partner_id) = {
        let t = b.find_txn(Some(&id)).expect("there");
        (t.is_transfer(), b.find_txn(t.link_id.as_deref()).map(|p| p.id.clone()))
    };
    {
        let t = b.find_txn_mut(&id).expect("there");
        if d.cleared && !t.cleared {
            t.cleared_on = Some(date_text(Local::now().date_naive()));
        }
        if !d.cleared {
            t.cleared_on = None;
        }
        t.cleared = d.cleared;
        t.date = date_text(d.date);
        t.memo = d.memo.trim().to_owned();
        t.icon = if d.is_transfer() { None } else { d.icon.clone() };
        t.amount = d.signed();
        t.changed_at = Some(stamp());
    }
    if d.is_transfer() {
        let other_id = d.other_account_id.clone().unwrap_or_default();
        let other_name = b.find_account(Some(&other_id)).map(|a| a.name.clone()).unwrap_or_default();
        b.find_txn_mut(&id).expect("there").kind = txn_kinds::TRANSFER.into();
        if was_transfer && partner_id.is_some() && !change_both {
            let t = b.find_txn_mut(&id).expect("there");
            t.payee = if t.amount < Decimal::ZERO { s::transfer_to(&other_name) } else { s::transfer_from(&other_name) };
        } else {
            if let Some(pid) = &partner_id
                && let Some(p) = b.find_txn_mut(pid)
                && p.account_id.as_deref() != Some(other_id.as_str())
            {
                p.cleared = false;
                p.cleared_on = None;
            }
            ledger::mirror_transfer(b, &id, &other_id);
        }
    } else {
        let category = baskets::ensure(b, &d.category);
        {
            let t = b.find_txn_mut(&id).expect("there");
            t.kind = if d.kind == KIND_REFUND {
                txn_kinds::REFUND.into()
            } else if d.signed() < Decimal::ZERO {
                txn_kinds::MONEY_OUT.into()
            } else {
                txn_kinds::MONEY_IN.into()
            };
            t.payee = d.payee.trim().to_owned();
            t.category = category;
        }
        if was_transfer && let Some(pid) = &partner_id {
            if change_both {
                b.transactions.retain(|x| &x.id != pid);
            } else if let Some(p) = b.find_txn_mut(pid) {
                p.link_id = None;
                p.kind = if p.amount < Decimal::ZERO { txn_kinds::MONEY_OUT.into() } else { txn_kinds::MONEY_IN.into() };
            }
        }
        b.find_txn_mut(&id).expect("there").link_id = None;
    }
    interest::sync(b, &id, d.interest);
    id
}

/// What's wrong with the interest typed for a payment, or None when it's fine (empty is fine: none).
pub fn interest_problem(text: &str, payment: Decimal) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    match crate::money::try_parse(text) {
        None => Some(s::INTEREST_BOX_PROBLEM.into()),
        Some(i) if i > payment => Some(s::interest_more_than_payment(payment)),
        Some(_) => None,
    }
}
