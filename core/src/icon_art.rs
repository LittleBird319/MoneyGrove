//! The picture set: small line drawings, each with a description that is spoken and the words it answers to.
//! Typing what something is for ("dog food", "Netflix", "SSI") finds the closest picture. (The drawings
//! themselves are made by the app; this is what they are and what they're called.)

pub struct Pic {
    pub id: &'static str,
    pub description: &'static str,
    pub words: &'static [&'static str],
}

pub const RECEIPT: &str = "receipt";
pub const PAYCHECK: &str = "paycheck";
pub const COINS: &str = "coins";
pub const REFUND: &str = "refund";
pub const POND: &str = "pond";
pub const TREE: &str = "tree";
pub const LOAN: &str = "loan";
pub const SPROUT: &str = "sprout";
pub const BASKET: &str = "basket";
pub const UMBRELLA: &str = "umbrella";
pub const BELL: &str = "bell";
pub const PAUSE: &str = "pause";
pub const SEED: &str = "seed";
pub const FULL_TREE: &str = "fulltree";
pub const CREDIT: &str = "credit";
pub const DEBT: &str = "debt";
pub const PIGGY: &str = "piggy";

pub const IN: &str = "in";
pub const OUT: &str = "out";
pub const TRANSFER: &str = "transfer";
pub const OTHER: &str = "other";
pub const INCOME: &str = "income";

pub static ALL: &[Pic] = &[
    Pic { id: "rent", description: "a house", words: &["rent", "mortgage", "housing", "lease", "landlord", "hoa", "home", "apartment"] },
    Pic { id: "electric", description: "an electric plug", words: &["electric", "electricity", "power", "energy", "utility", "utilities", "gas and electric", "duke energy", "con ed"] },
    Pic { id: "flame", description: "a flame", words: &["heating", "heat", "natural gas", "propane", "gas bill", "gas company", "oil heat"] },
    Pic { id: "faucet", description: "a water faucet", words: &["water", "sewer", "water bill", "water and sewer"] },
    Pic { id: "trash", description: "a trash can", words: &["trash", "garbage", "waste", "recycling", "dumpster"] },
    Pic { id: "phone", description: "a cell phone", words: &["phone", "cell", "cell phone", "mobile", "verizon", "wireless", "t-mobile", "at&t", "cricket", "metro", "boost", "mint mobile", "lifeline", "assurance"] },
    Pic { id: "internet", description: "a computer", words: &["internet", "wifi", "wi-fi", "broadband", "comcast", "xfinity", "spectrum", "fiber", "computer", "laptop", "software", "app"] },
    Pic { id: "tv", description: "a TV", words: &["tv", "television", "streaming", "netflix", "hulu", "disney", "disney plus", "cable", "youtube tv", "hbo", "max", "peacock", "paramount", "prime video", "roku", "sling", "apple tv"] },
    Pic { id: "music", description: "a music note", words: &["music", "spotify", "pandora", "apple music", "audible", "concert", "sirius", "siriusxm", "podcast"] },
    Pic { id: "book", description: "an open book", words: &["book", "books", "kindle", "library", "magazine", "newspaper", "bookshare", "braille"] },
    Pic { id: "game", description: "a game controller", words: &["games", "game", "gaming", "xbox", "playstation", "nintendo", "steam"] },
    Pic { id: "cart", description: "a grocery cart", words: &["grocery", "groceries", "food", "supermarket", "walmart", "aldi", "kroger", "publix", "safeway", "target", "costco", "trader joe's", "whole foods", "food lion", "giant", "instacart", "shopping"] },
    Pic { id: "ebt", description: "a card with a stalk of wheat", words: &["ebt", "snap", "snap benefits", "food stamp benefits", "ebt benefits", "food stamps", "wic", "food benefits", "food assistance"] },
    Pic { id: "dining", description: "a fork and knife", words: &["restaurant", "restaurants", "dining", "dining out", "eating out", "takeout", "take out", "doordash", "grubhub", "uber eats", "pizza", "mcdonald's", "fast food", "lunch", "dinner", "breakfast"] },
    Pic { id: "coffee", description: "a coffee cup", words: &["coffee", "starbucks", "dunkin", "cafe", "tea", "snack", "snacks"] },
    Pic { id: "soap", description: "a soap bottle", words: &["household", "toiletries", "cleaning", "cleaning supplies", "soap", "toilet paper", "paper towels", "personal care"] },
    Pic { id: "laundry", description: "a washing machine", words: &["laundry", "laundromat", "dry cleaning", "detergent"] },
    Pic { id: "shirt", description: "a shirt", words: &["clothes", "clothing", "shoes", "apparel", "coat"] },
    Pic { id: "scissors", description: "a pair of scissors", words: &["haircut", "hair", "salon", "barber", "beauty", "nails"] },
    Pic { id: "pills", description: "a pill bottle", words: &["pharmacy", "prescription", "prescriptions", "medicine", "medication", "meds", "walgreens", "cvs", "rite aid", "pills", "vitamins"] },
    Pic { id: "doctor", description: "a stethoscope", words: &["doctor", "doctors", "medical", "hospital", "clinic", "copay", "co-pay", "health", "health care", "urgent care", "therapy", "therapist", "counseling", "eye doctor", "optometrist", "glasses"] },
    Pic { id: "tooth", description: "a tooth", words: &["dental", "dentist", "teeth", "orthodontist", "braces", "tooth"] },
    Pic { id: "shield", description: "a shield", words: &["insurance", "geico", "progressive", "state farm", "allstate", "renters insurance", "life insurance", "car insurance", "health insurance", "coverage", "warranty"] },
    Pic { id: "car", description: "a car", words: &["car", "auto", "vehicle", "truck", "car payment", "registration", "dmv", "parking", "tolls", "oil change"] },
    Pic { id: "gaspump", description: "a gas pump", words: &["gas", "fuel", "gasoline", "gas station", "shell", "exxon", "bp", "chevron", "sunoco", "speedway", "wawa", "sheetz", "circle k"] },
    Pic { id: "bus", description: "a bus", words: &["bus", "transit", "train", "subway", "metro card", "paratransit", "transportation", "bus pass", "amtrak", "greyhound"] },
    Pic { id: "taxi", description: "a taxi", words: &["taxi", "cab", "uber", "lyft", "rideshare", "ride share", "ride"] },
    Pic { id: "plane", description: "an airplane", words: &["travel", "vacation", "flight", "airline", "hotel", "trip", "airbnb"] },
    Pic { id: "wrench", description: "a wrench", words: &["repair", "repairs", "maintenance", "plumber", "mechanic", "hardware", "home depot", "lowe's", "tools", "handyman"] },
    Pic { id: "paw", description: "a paw print", words: &["pet", "pets", "dog", "cat", "vet", "veterinarian", "petsmart", "petco", "chewy", "dog food", "cat food", "guide dog", "service dog"] },
    Pic { id: "baby", description: "a baby bottle", words: &["baby", "diapers", "formula", "childcare", "child care", "daycare", "babysitter", "kids", "child", "children", "school supplies"] },
    Pic { id: "cap", description: "a graduation cap", words: &["school", "tuition", "college", "university", "education", "class", "classes", "student", "textbooks", "training"] },
    Pic { id: "gift", description: "a gift", words: &["gift", "gifts", "present", "presents", "birthday", "pattmas", "holiday", "holidays"] },
    Pic { id: "heart", description: "a heart", words: &["donation", "donations", "charity", "church", "tithe", "tithing", "offering", "giving"] },
    Pic { id: "dumbbell", description: "a dumbbell", words: &["gym", "fitness", "planet fitness", "ymca", "exercise", "workout"] },
    Pic { id: "envelope", description: "an envelope", words: &["mail", "postage", "stamps", "usps", "post office", "shipping", "ups", "fedex", "po box"] },
    Pic { id: "calculator", description: "a calculator", words: &["tax", "taxes", "irs", "accountant", "h&r block", "tax prep", "property tax"] },
    Pic { id: "percent", description: "a percent sign", words: &["fee", "fees", "bank fee", "overdraft fee", "service charge", "finance charge", "interest charge", "late fee", "atm fee"] },
    Pic { id: "credit", description: "a credit card", words: &["credit card", "credit", "visa", "mastercard", "discover", "amex", "american express", "capital one", "card payment", "chase card"] },
    Pic { id: "debt", description: "stairs going down, for paying it off a step at a time", words: &["debt", "loan", "loans", "payment plan", "student loan", "student loans", "payoff", "pay off", "owe", "installment", "collections", "afterpay", "klarna", "affirm", "personal loan", "medical bill payment plan"] },
    Pic { id: "receipt", description: "a receipt", words: &["expense", "expenses", "spending", "purchase", "purchases", "store", "misc", "miscellaneous", "other expenses", "bought"] },
    Pic { id: "other", description: "a bill", words: &["bill", "bills", "invoice", "statement", "payment"] },
    Pic { id: "paycheck", description: "a paycheck", words: &["paycheck", "pay", "salary", "wages", "payroll", "direct deposit", "job", "work", "income", "earnings", "tips"] },
    Pic { id: "ssi", description: "a building with columns and a check in front", words: &["ssi", "ssdi", "social security", "benefits", "government", "disability", "disability benefits", "pension", "va", "veterans benefits", "unemployment", "tanf", "child support", "stimulus"] },
    Pic { id: "allowance", description: "a coin pouch", words: &["allowance", "pocket money", "spending money", "chores", "weekly allowance"] },
    Pic { id: "piggy", description: "a piggy bank", words: &["savings", "save", "saving", "emergency fund", "nest egg", "rainy day"] },
    Pic { id: "coins", description: "a stack of coins", words: &["cash", "atm", "withdrawal", "interest", "dividend", "dividends", "change", "coins"] },
    Pic { id: "refund", description: "an arrow curving back", words: &["refund", "return", "returned", "reimbursement", "rebate", "cash back", "tax refund"] },
    Pic { id: "in", description: "money in: an arrow down into a line", words: &[] },
    Pic { id: "out", description: "money out: an arrow up from a line", words: &[] },
    Pic { id: "transfer", description: "a transfer: arrows going both ways", words: &[] },
    Pic { id: "income", description: "money in: an arrow down into a line", words: &[] },
    Pic { id: "loan", description: "a loan paper with a dollar sign", words: &["loan papers", "loan account", "car loan", "mortgage loan"] },
    Pic { id: "sprout", description: "a sprout", words: &["paid off", "sprout", "fresh start"] },
    Pic { id: "basket", description: "a woven basket", words: &["basket", "envelope budget"] },
    Pic { id: "umbrella", description: "an umbrella", words: &["emergency", "emergency fund", "rainy day fund", "just in case"] },
    Pic { id: "bell", description: "a bell, for due", words: &[] },
    Pic { id: "pause", description: "pause bars, for paused", words: &[] },
    Pic { id: "seed", description: "a seed", words: &[] },
    Pic { id: "fulltree", description: "a full tree with fruit", words: &[] },
    Pic { id: "basket0", description: "an empty basket", words: &[] },
    Pic { id: "basket1", description: "a basket with a little fruit", words: &[] },
    Pic { id: "basket2", description: "a basket more than half full", words: &[] },
    Pic { id: "basket3", description: "a full basket", words: &[] },
    Pic { id: "pond", description: "a pond", words: &["checking"] },
    Pic { id: "tree", description: "a small tree", words: &[] },
];

pub fn info(id: &str) -> Option<&'static Pic> {
    ALL.iter().find(|p| p.id == id)
}

/// What a picture is called: "a paw print". Anything unknown is a bill.
pub fn describe(id: &str) -> &'static str {
    info(id).map(|p| p.description).unwrap_or("a bill")
}

/// The pictures to choose from for a bill or a transaction (not the plain in, out and transfer arrows).
pub fn choosable() -> impl Iterator<Item = &'static Pic> {
    const SKIP: [&str; 15] = [IN, OUT, TRANSFER, INCOME, POND, TREE, SPROUT, BELL, PAUSE, SEED, FULL_TREE, "basket0", "basket1", "basket2", "basket3"];
    ALL.iter().filter(|p| !SKIP.contains(&p.id))
}

fn clean(text: &str) -> String {
    let mut s = String::new();
    let mut gap = false;
    for c in text.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || "&'+-".contains(c) {
            if gap && !s.is_empty() {
                s.push(' ');
            }
            gap = false;
            s.push(c);
        } else {
            gap = true;
        }
    }
    s
}

fn has(padded: &str, phrase: &str) -> bool {
    let p = clean(phrase);
    if p.is_empty() {
        return false;
    }
    // a plain s on the end: "dogs" finds "dog"
    padded.contains(&format!(" {p} ")) || padded.contains(&format!(" {p}s "))
}

/// The picture whose words best fit the text: the longest word or phrase found as whole words wins, so
/// "student loan" goes to debt, not school. A picture's own description counts a little too. None when nothing fits.
pub fn find(text: &str) -> Option<&'static str> {
    let c = clean(text);
    if c.is_empty() {
        return None;
    }
    let s = format!(" {c} ");
    let mut best = None;
    let mut best_score = 0;
    for p in ALL {
        if p.words.is_empty() {
            continue;
        }
        for w in p.words {
            let score = w.len() * 10;
            if score > best_score && has(&s, w) {
                best = Some(p.id);
                best_score = score;
            }
        }
        for w in p.description.to_lowercase().split([' ', ',', ':']) {
            if w.len() < 3 || matches!(w, "and" | "the" | "for" | "with") {
                continue;
            }
            let score = w.len() * 10 - 5;
            if score > best_score && has(&s, w) {
                best = Some(p.id);
                best_score = score;
            }
        }
    }
    best
}
