//! The garden: the picture beside the list, for anyone who can see it. Each everyday account is a pond, each
//! savings account or goal a tree, each card a card, this month's spending baskets of fruit, and the bird with
//! its nest. A port of the C# GardenView: the same places, sizes and colors.
//!
//! Everything is laid out at a base size (a label line 15 high), then drawn larger with the text size and the
//! "Larger pictures" choice. The shapes are drawn here; the words are handed back for the window to draw in
//! its own font, so they come out the size of the rest of the app.

use crate::baskets;
use crate::ledger;
use crate::model::{Account, Budget};
use crate::money;
use crate::pictures;
use crate::s;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use std::collections::HashMap;
use tiny_skia::{Color, FillRule, LineCap, Paint, PathBuilder, Pixmap, Rect, Stroke, StrokeDash, Transform};

/// How long the bird flies, and how long it stays where it landed with the label showing.
pub const TRIP_SECONDS: f64 = 1.8;
pub const STAY_SECONDS: f64 = 2.5;
/// One line of label text, at the base size.
pub const LINE: f32 = 15.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colors {
    Light,
    Dark,
    /// Windows high contrast: only the window and text colors, which are passed in.
    HighContrast { window: [u8; 3], text: [u8; 3] },
}

#[derive(Clone, Debug)]
pub struct Options {
    pub colors: Colors,
    pub numbers_only: bool,
    pub bird_off: bool,
    pub save_trouble: bool,
}

/// Words to draw, at the base size: centered across `w` from `x`, its top at `y`.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub bold: bool,
    /// Drawn on a plain backing with a thin border ("Not saved", where the bird landed).
    pub backed: bool,
    /// Left-aligned at x rather than centered (only for backed labels, which are placed by the caller).
    pub color: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Spot {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h * 0.45)
    }
}

/// The garden laid out for a width: where everything is, the words, and how tall it all is.
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub spots: HashMap<String, Spot>,
    pub nest: (f32, f32),
    pub labels: Vec<Label>,
    shapes: Vec<Shape>,
    pub colors: Colors,
}

#[derive(Clone, Debug)]
enum Shape {
    FillEllipse(f32, f32, f32, f32, [u8; 3]),
    Ellipse(f32, f32, f32, f32, [u8; 3], f32),
    FillRect(f32, f32, f32, f32, [u8; 3]),
    Rect(f32, f32, f32, f32, [u8; 3], f32),
    Line(f32, f32, f32, f32, [u8; 3], f32),
    DashLine(f32, f32, f32, f32, [u8; 3], f32),
    /// Points, closed or not, filled or not.
    Poly(Vec<(f32, f32)>, Option<[u8; 3]>, Option<([u8; 3], f32)>, bool),
    /// An arc of an ellipse in the box, from `start` degrees for `sweep` degrees (clockwise, as in .NET).
    Arc(f32, f32, f32, f32, f32, f32, [u8; 3], f32),
    /// Water inside an ellipse up to a level: the box, the water's top, the water color and the line color.
    Pond(f32, f32, f32, f32, f32, [u8; 3], [u8; 3], bool),
    /// A leaf, drawn with two curves.
    Leaf(Vec<(f32, f32)>, [u8; 3], [u8; 3], f32),
}

// The colors, light and dark, in the C# order. Each shape stands out from its background by at least 3 to 1.
const LIGHT: [[u8; 3]; 18] = [
    [248, 249, 245], [33, 37, 35], [62, 122, 172], [30, 70, 110], [105, 80, 50], [100, 70, 42], [105, 80, 50],
    [58, 128, 66], [28, 80, 38], [205, 85, 40], [60, 20, 5], [176, 122, 62], [95, 62, 28], [140, 100, 58],
    [85, 58, 30], [55, 92, 140], [22, 40, 66], [230, 160, 40],
];
const DARK: [[u8; 3]; 18] = [
    [32, 32, 32], [238, 240, 236], [80, 150, 215], [160, 205, 240], [150, 118, 80], [160, 120, 78], [150, 118, 80],
    [85, 170, 95], [160, 220, 160], [235, 120, 70], [255, 200, 165], [200, 150, 90], [240, 205, 150], [175, 132, 88],
    [225, 190, 140], [105, 155, 215], [200, 220, 245], [240, 180, 60],
];

#[derive(Clone, Copy)]
enum C {
    Background = 0,
    Ink,
    Water,
    WaterEdge,
    Bank,
    Bark,
    Soil,
    Leaf,
    LeafEdge,
    Fruit,
    FruitEdge,
    Wicker,
    WickerEdge,
    Nest,
    NestEdge,
    BirdBody,
    BirdEdge,
    Beak,
}

/// Whether a color is a fill (which turns to the window color in high contrast) or a line (the text color).
fn col(colors: Colors, c: C) -> [u8; 3] {
    match colors {
        Colors::Light => LIGHT[c as usize],
        Colors::Dark => DARK[c as usize],
        Colors::HighContrast { window, text } => match c {
            C::Background | C::Water | C::Leaf | C::Wicker | C::Nest | C::BirdBody => window,
            _ => text,
        },
    }
}

pub fn background(colors: Colors) -> [u8; 3] {
    col(colors, C::Background)
}

pub fn ink(colors: Colors) -> [u8; 3] {
    col(colors, C::Ink)
}

fn columns(width: f32) -> usize {
    if width >= 250.0 { 2 } else { 1 }
}

/// Open credit card accounts that aren't trees.
fn cards<'a>(b: &'a Budget) -> Vec<&'a Account> {
    b.open_accounts().filter(|a| a.is_credit() && !pictures::is_tree(b, a)).collect()
}

/// This month's four biggest baskets: name, amount spent, and how many fruit are drawn (1 to 5).
pub fn spent_this_month(b: &Budget) -> Vec<(String, Decimal, i32)> {
    let month = baskets::this_month();
    let mut totals: Vec<(String, Decimal)> = Vec::new();
    for t in b.transactions.iter().filter(|t| !t.is_transfer() && t.amount < Decimal::ZERO && t.date.starts_with(&month)) {
        let name = if t.category.trim().is_empty() { s::NO_CATEGORY.to_owned() } else { baskets::top_level(&t.category) };
        match totals.iter_mut().find(|(n, _)| *n == name) {
            Some((_, sum)) => *sum -= t.amount,
            None => totals.push((name, -t.amount)),
        }
    }
    // Biggest first; a tie keeps the order the baskets were first spent from, as .NET's stable sort does.
    totals.sort_by(|a, b| b.1.cmp(&a.1));
    totals.truncate(4);
    let most = totals.iter().map(|x| x.1).max().unwrap_or(Decimal::ONE).max(Decimal::new(1, 2));
    totals
        .into_iter()
        .map(|(n, t)| {
            let f = (Decimal::from(5) * t / most).ceil().to_i32().unwrap_or(1).max(1);
            (n, t, f)
        })
        .collect()
}

/// The whole picture in words: each pond and tree, the bird and its nest, and this month's baskets.
pub fn describe(b: &Budget, bird: Option<(bool, Option<&str>)>, trouble: bool) -> String {
    let mut parts = Vec::new();
    for a in b.open_accounts() {
        if pictures::is_tree(b, a) {
            parts.push(s::garden_tree(&a.name, &pictures::describe_tree(b, a).unwrap_or_default()));
        } else if pictures::is_pond(b, a) {
            parts.push(s::garden_pond(&a.name, &pictures::describe_pond(b, a).unwrap_or_default()));
        } else if a.is_credit() {
            parts.push(s::garden_card(&a.name, pictures::owed(b, a), a.is_loan(), ledger::is_paid_off(b, a)));
        }
    }
    if let Some((bird_off, name)) = bird {
        let first_pond = b.open_accounts().find(|a| pictures::is_pond(b, a)).map(|a| a.name.as_str());
        if !bird_off && !trouble {
            parts.push(s::garden_bird(name, first_pond));
        }
        let spent = spent_this_month(b);
        parts.push(if spent.is_empty() {
            s::GARDEN_NO_BASKETS.to_owned()
        } else {
            s::garden_baskets(&spent.iter().map(|x| s::garden_basket(&x.0, x.1, x.2)).collect::<Vec<_>>())
        });
    }
    let mut said = parts.join(" ");
    if trouble {
        said.push(' ');
        said.push_str(s::GARDEN_NOT_SAVED_SAID);
    }
    said
}

/// How tall everything is at a width, at the base size.
pub fn content_height(b: &Budget, width: f32) -> f32 {
    let cols = columns(width);
    let trees = b.open_accounts().filter(|a| pictures::is_tree(b, a)).count();
    let ponds = b.open_accounts().filter(|a| pictures::is_pond(b, a)).count();
    let cards = cards(b).len();
    let basket_rows = if width >= 250.0 { 1 } else { 2 };
    10.0 + (trees.div_ceil(cols) * 170) as f32
        + (ponds.div_ceil(cols).max(1) * 120) as f32
        + (cards.div_ceil(cols) * 100) as f32
        + (basket_rows * 90) as f32
}

/// The width the garden would like at the base size: two trees side by side.
pub const WANTED_WIDTH: f32 = 300.0;

struct Builder {
    colors: Colors,
    shapes: Vec<Shape>,
    labels: Vec<Label>,
}

impl Builder {
    fn c(&self, c: C) -> [u8; 3] {
        col(self.colors, c)
    }

    fn label(&mut self, text: &str, x: f32, y: f32, w: f32) {
        let ink = self.c(C::Ink);
        self.labels.push(Label { text: text.to_owned(), x, y, w, bold: false, backed: false, color: ink });
    }

    fn fill_and_edge(&mut self, x: f32, y: f32, w: f32, h: f32, fill: C, edge: C, width: f32) {
        self.shapes.push(Shape::FillEllipse(x, y, w, h, self.c(fill)));
        self.shapes.push(Shape::Ellipse(x, y, w, h, self.c(edge), width));
    }

    fn numbers(&mut self, b: &Budget, a: &Account, bx: Spot) {
        self.label(&a.name, bx.x, bx.y + 30.0, bx.w);
        self.label(&pictures::describe_tree(b, a).unwrap_or_default(), bx.x, bx.y + 30.0 + LINE + 4.0, bx.w);
    }

    fn tree(&mut self, b: &Budget, a: &Account, bx: Spot) {
        let stage = pictures::stage(b, a);
        let cx = bx.x + bx.w / 2.0;
        let ground = bx.y + 92.0;
        let soil = self.c(C::Soil);
        let bark = self.c(C::Bark);
        self.shapes.push(Shape::Line(cx - 34.0, ground, cx + 34.0, ground, soil, 2.5));
        match stage {
            pictures::SEED => self.shapes.push(Shape::FillEllipse(cx - 6.0, ground - 8.0, 12.0, 8.0, bark)),
            pictures::SPROUT => {
                self.shapes.push(Shape::FillRect(cx - 1.5, ground - 24.0, 3.0, 24.0, bark));
                self.fill_and_edge(cx - 14.0, ground - 30.0, 13.0, 8.0, C::Leaf, C::LeafEdge, 1.5);
                self.fill_and_edge(cx + 1.0, ground - 26.0, 13.0, 8.0, C::Leaf, C::LeafEdge, 1.5);
            }
            _ => {
                let small = stage == pictures::SMALL_TREE;
                let (size, trunk) = if small { (44.0, 26.0) } else { (70.0, 34.0) };
                let half = if small { 3.0 } else { 5.0 };
                self.shapes.push(Shape::FillRect(cx - half, ground - trunk, half * 2.0, trunk, bark));
                let (x, y) = (cx - size / 2.0, ground - trunk - size + 8.0);
                self.fill_and_edge(x, y, size, size, C::Leaf, C::LeafEdge, 1.5);
                // Fruit, from money that came in this month.
                const SPOTS: [(f32, f32); 6] = [(0.3, 0.35), (0.62, 0.3), (0.45, 0.55), (0.72, 0.58), (0.25, 0.62), (0.5, 0.2)];
                let fruit = pictures::fruit(b, a).clamp(0, 6) as usize;
                for &(u, v) in &SPOTS[..fruit] {
                    self.fill_and_edge(x + size * u - 5.0, y + size * v - 5.0, 10.0, 10.0, C::Fruit, C::FruitEdge, 1.6);
                }
            }
        }
        self.label(&a.name, bx.x, ground + 4.0, bx.w);
        let words = pictures::describe_tree(b, a).unwrap_or_else(|| s::tree_stage_name(stage).to_owned());
        self.label(&words, bx.x, ground + 4.0 + LINE, bx.w);
    }

    fn pond(&mut self, b: &Budget, a: &Account, bx: Spot) {
        let (x, y, w, h) = (bx.x + 8.0, bx.y + 10.0, bx.w - 16.0, 54.0);
        // The water level follows the balance against the highest it has been lately, and never runs dry.
        let level = 0.3 + 0.65 * pictures::pond_fullness(b, a) as f32;
        let top = y + h - h * level;
        let dashed = matches!(self.colors, Colors::HighContrast { .. });
        self.shapes.push(Shape::Pond(x, y, w, h, top, self.c(C::Water), self.c(C::WaterEdge), dashed));
        self.shapes.push(Shape::Ellipse(x, y, w, h, self.c(C::Bank), 2.5));
        self.label(&a.name, bx.x, y + h + 4.0, bx.w);
        self.label(&money::balance(Some(a), ledger::total(b, a), false), bx.x, y + h + 4.0 + LINE, bx.w);
    }

    fn nest(&mut self, x: f32, y: f32) {
        self.fill_and_edge(x - 14.0, y - 5.0, 28.0, 12.0, C::Nest, C::NestEdge, 1.8);
        self.shapes.push(Shape::Arc(x - 10.0, y - 3.0, 20.0, 7.0, 10.0, 160.0, self.c(C::NestEdge), 1.8));
    }

    /// A twig come loose, lying below the nest; "Not saved" goes under it.
    fn trouble(&mut self, x: f32, y: f32) {
        let edge = self.c(C::NestEdge);
        self.shapes.push(Shape::Line(x - 4.0, y + 14.0, x + 16.0, y + 20.0, edge, 2.4));
        self.shapes.push(Shape::Line(x + 8.0, y + 17.0, x + 12.0, y + 12.0, edge, 2.4));
        let ink = self.c(C::Ink);
        // Placed to the left of the twig by the window, once it knows how wide the words are: x is the right edge.
        self.labels.push(Label { text: s::GARDEN_NOT_SAVED_LABEL.to_owned(), x: x - 8.0, y: y + 26.0, w: 0.0, bold: true, backed: true, color: ink });
    }

    fn card(&mut self, b: &Budget, a: &Account, bx: Spot) {
        let owed = pictures::owed(b, a);
        let paid_off = owed <= Decimal::ZERO && ledger::is_paid_off(b, a);
        let (size, top) = (46.0, bx.y + 6.0);
        let cx = bx.x + bx.w / 2.0;
        let beside = owed > Decimal::ZERO || paid_off;
        let left = if beside { cx - size - 4.0 } else { cx - size / 2.0 };
        if a.is_loan() { self.loan_icon(left, top, size, size) } else { self.credit_icon(left, top, size, size) }
        // Owed: stairs going down, for paying it off a step at a time. Paid off: a sprout, where the stairs were.
        if owed > Decimal::ZERO {
            self.stairs_icon(cx + 4.0, top + 4.0, size - 8.0, size - 8.0);
        } else if paid_off {
            self.sprout_icon(cx + 4.0, top + 2.0, size - 6.0, size - 6.0);
        }
        self.label(&a.name, bx.x, top + size + 2.0, bx.w);
        let short = if owed > Decimal::ZERO {
            s::card_owed_short(owed)
        } else if paid_off {
            s::PAID_OFF_SHORT.to_owned()
        } else {
            s::CARD_NOTHING_OWED_SHORT.to_owned()
        };
        self.label(&short, bx.x, top + size + 2.0 + LINE + 2.0, bx.w);
    }

    fn icon_pen(&self) -> ([u8; 3], [u8; 3], [u8; 3], f32) {
        (self.c(C::Ink), self.c(C::WaterEdge), self.c(C::Fruit), 2.0)
    }

    fn credit_icon(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (ink, teal, clay, pw) = self.icon_pen();
        let (px, py) = (|u: f32| x + w * u, |v: f32| y + h * v);
        self.shapes.push(Shape::Rect(px(0.08), py(0.22), w * 0.84, h * 0.56, ink, pw));
        if !matches!(self.colors, Colors::HighContrast { .. }) {
            self.shapes.push(Shape::FillRect(px(0.08), py(0.33), w * 0.84, h * 0.1, self.c(C::Water)));
        }
        self.shapes.push(Shape::Line(px(0.08), py(0.38), px(0.92), py(0.38), ink, pw));
        self.shapes.push(Shape::Rect(px(0.18), py(0.5), w * 0.16, h * 0.12, clay, pw));
        self.shapes.push(Shape::Line(px(0.5), py(0.66), px(0.82), py(0.66), ink, pw));
        let _ = teal;
    }

    fn stairs_icon(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (ink, teal, _, pw) = self.icon_pen();
        let p = |u: f32, v: f32| (x + w * u, y + h * v);
        let steps = [(0.1, 0.2), (0.3, 0.2), (0.3, 0.4), (0.5, 0.4), (0.5, 0.6), (0.7, 0.6), (0.7, 0.8), (0.9, 0.8)];
        self.shapes.push(Shape::Poly(steps.iter().map(|&(u, v)| p(u, v)).collect(), None, Some((ink, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.1, 0.2), p(0.1, 0.88), p(0.9, 0.88)], None, Some((ink, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.62, 0.18), p(0.84, 0.4)], None, Some((teal, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.84, 0.27), p(0.84, 0.4), p(0.71, 0.4)], None, Some((teal, pw)), false));
    }

    fn loan_icon(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (ink, teal, _, pw) = self.icon_pen();
        let p = |u: f32, v: f32| (x + w * u, y + h * v);
        let sheet = [(0.24, 0.08), (0.64, 0.08), (0.78, 0.22), (0.78, 0.92), (0.24, 0.92), (0.24, 0.08)];
        self.shapes.push(Shape::Poly(sheet.iter().map(|&(u, v)| p(u, v)).collect(), None, Some((ink, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.64, 0.08), p(0.64, 0.22), p(0.78, 0.22)], None, Some((ink, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.34, 0.78), p(0.68, 0.78)], None, Some((ink, pw)), false));
        self.labels.push(Label { text: "$".to_owned(), x: x + w * 0.24, y: y + h * 0.3, w: w * 0.54, bold: true, backed: false, color: teal });
    }

    fn sprout_icon(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (ink, teal, _, pw) = self.icon_pen();
        let p = |u: f32, v: f32| (x + w * u, y + h * v);
        self.shapes.push(Shape::Poly(vec![p(0.2, 0.86), p(0.8, 0.86)], None, Some((ink, pw)), false));
        self.shapes.push(Shape::Poly(vec![p(0.5, 0.86), p(0.5, 0.46)], None, Some((teal, pw)), false));
        let leaf = self.c(C::Leaf);
        self.shapes.push(Shape::Leaf(vec![p(0.5, 0.5), p(0.36, 0.28), p(0.16, 0.3), p(0.14, 0.42), p(0.24, 0.56), p(0.42, 0.56), p(0.5, 0.5)], leaf, teal, pw));
        self.shapes.push(Shape::Leaf(vec![p(0.5, 0.42), p(0.62, 0.2), p(0.84, 0.2), p(0.86, 0.32), p(0.78, 0.46), p(0.6, 0.48), p(0.5, 0.42)], leaf, teal, pw));
    }

    fn basket(&mut self, bx: Spot, name: &str, fruit: i32) {
        let (cx, top) = (bx.x + bx.w / 2.0, bx.y + 18.0);
        for i in 0..fruit.clamp(0, 5) {
            let f = i as f32;
            self.fill_and_edge(cx - 20.0 + f * 8.0, top - 9.0 + (i % 2) as f32 * 2.0, 9.0, 9.0, C::Fruit, C::FruitEdge, 1.6);
        }
        let shape = vec![(cx - 22.0, top), (cx + 22.0, top), (cx + 16.0, top + 22.0), (cx - 16.0, top + 22.0)];
        let edge = self.c(C::WickerEdge);
        self.shapes.push(Shape::Poly(shape, Some(self.c(C::Wicker)), Some((edge, 1.8)), true));
        self.shapes.push(Shape::Line(cx - 19.0, top + 8.0, cx + 19.0, top + 8.0, edge, 1.8));
        self.shapes.push(Shape::Line(cx - 17.0, top + 15.0, cx + 17.0, top + 15.0, edge, 1.8));
        self.label(name, bx.x, top + 26.0, bx.w);
    }
}

/// Lays the garden out for a width, at the base size.
pub fn layout(b: &Budget, opts: &Options, width: f32) -> Scene {
    let mut g = Builder { colors: opts.colors, shapes: Vec::new(), labels: Vec::new() };
    let mut spots = HashMap::new();
    let cols = columns(width);
    let cell = (width - 20.0) / cols as f32;
    let mut y = 10.0;
    let place = |i: usize, y: f32, row: f32, h: f32| Spot { x: 10.0 + (i % cols) as f32 * cell, y: y + (i / cols) as f32 * row, w: cell, h };

    // Trees across the top.
    let trees: Vec<&Account> = b.open_accounts().filter(|a| pictures::is_tree(b, a)).collect();
    for (i, a) in trees.iter().enumerate() {
        let bx = place(i, y, 170.0, 160.0);
        spots.insert(format!("a:{}", a.id), bx);
        if opts.numbers_only { g.numbers(b, a, bx) } else { g.tree(b, a, bx) }
    }
    y += (trees.len().div_ceil(cols) * 170) as f32;

    // Ponds, with the nest on the first one's bank.
    let ponds: Vec<&Account> = b.open_accounts().filter(|a| pictures::is_pond(b, a)).collect();
    let mut nest = (width - 30.0, y + 20.0);
    for (i, a) in ponds.iter().enumerate() {
        let bx = place(i, y, 120.0, 110.0);
        spots.insert(format!("a:{}", a.id), bx);
        g.pond(b, a, bx);
        if i == 0 {
            nest = (bx.x + bx.w - 22.0, bx.y + 18.0);
        }
    }
    g.nest(nest.0, nest.1);
    if opts.save_trouble {
        g.trouble(nest.0, nest.1);
    }
    y += if ponds.is_empty() { 40.0 } else { (ponds.len().div_ceil(cols) * 120) as f32 };

    // Credit cards that aren't growing a tree: a card, and the stairs going down beside it while money is owed.
    let cards = cards(b);
    for (i, a) in cards.iter().enumerate() {
        let bx = place(i, y, 100.0, 95.0);
        spots.insert(format!("a:{}", a.id), bx);
        g.card(b, a, bx);
    }
    y += (cards.len().div_ceil(cols) * 100) as f32;

    // Baskets: where this month's money went, up to four, two to a row when the panel is narrow.
    let spent = spent_this_month(b);
    let per_row = if width >= 250.0 { 4 } else { 2 };
    let bw = (width - 20.0) / per_row as f32;
    for (i, (name, _, fruit)) in spent.iter().enumerate() {
        let bx = Spot { x: 10.0 + (i % per_row) as f32 * bw, y: y + (i / per_row) as f32 * 90.0, w: bw, h: 85.0 };
        spots.insert(format!("b:{}", name.to_lowercase()), bx);
        if i == 0 {
            spots.insert("b:".to_owned(), bx);
        }
        g.basket(bx, name, *fruit);
    }

    Scene { width, height: content_height(b, width), spots, nest, labels: g.labels, shapes: g.shapes, colors: opts.colors }
}

/// The bird's trip under way: where from and to, and what it carries.
#[derive(Clone, Debug)]
pub struct Trip {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub drop: bool,
    pub nothing: bool,
    pub label: Option<String>,
}

impl Scene {
    /// Where a trip goes: from an account (or the nest) to an account, a basket, or home to the nest.
    pub fn trip(&self, from_account: Option<&str>, to_account: Option<&str>, basket: Option<&str>, drop: bool) -> Trip {
        let at = |key: String| self.spots.get(&key).map(|s| s.center());
        let from = from_account.and_then(|id| at(format!("a:{id}"))).unwrap_or(self.nest);
        let to = to_account
            .and_then(|id| at(format!("a:{id}")))
            .or_else(|| basket.and_then(|n| at(format!("b:{}", n.to_lowercase()))))
            .or_else(|| basket.and_then(|_| at("b:".to_owned())))
            .unwrap_or(self.nest);
        Trip { from, to, drop, nothing: false, label: basket.map(str::to_owned) }
    }

    /// Ctrl+S worked: the bird hops down into its nest, and "Saved" shows for a moment.
    pub fn settle(&self) -> Trip {
        let (x, y) = self.nest;
        Trip { from: (x - 60.0, y - 55.0), to: (x, y - 12.0), drop: false, nothing: true, label: Some(s::GARDEN_SAVED_LABEL.to_owned()) }
    }

    /// Where the bird is: `t` from 0 to 1 along a trip (an easy arc up and over), or at rest by the nest.
    pub fn bird_at(&self, trip: Option<&Trip>, t: f64, trouble: bool) -> (f32, f32) {
        let Some(tr) = trip else {
            let (x, y) = self.nest;
            return if trouble { (x - 34.0, y - 4.0) } else { (x, y - 12.0) };
        };
        let lift = ((tr.to.0 - tr.from.0).abs() / 2.0 + 35.0).min(70.0);
        let t = t.clamp(0.0, 1.0);
        let u = (if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 }) as f32;
        (tr.from.0 + (tr.to.0 - tr.from.0) * u, tr.from.1 + (tr.to.1 - tr.from.1) * u - lift * (std::f32::consts::PI * u).sin())
    }

    /// Draws the scene's shapes (not its words) at a scale, into a new picture of the given pixel size.
    pub fn render(&self, scale: f32, width_px: u32, height_px: u32) -> Option<Pixmap> {
        let mut pm = Pixmap::new(width_px.max(1), height_px.max(1))?;
        let [r, g, b] = background(self.colors);
        pm.fill(Color::from_rgba8(r, g, b, 255));
        let tf = Transform::from_scale(scale, scale);
        for s in &self.shapes {
            draw_shape(&mut pm, s, tf);
        }
        Some(pm)
    }

    /// Draws the bird at a point: `flap` lifts its wing, and it carries a drop or a fruit while flying.
    pub fn draw_bird(&self, pm: &mut Pixmap, scale: f32, (x, y): (f32, f32), flap: f32, carrying: Option<bool>) {
        let tf = Transform::from_scale(scale, scale);
        let c = |k| col(self.colors, k);
        let hc = matches!(self.colors, Colors::HighContrast { .. });
        let eye = if hc { c(C::BirdEdge) } else { [255, 255, 255] };
        let shapes = [
            Shape::FillEllipse(x - 13.0, y - 9.0, 26.0, 18.0, c(C::BirdBody)),
            Shape::Ellipse(x - 13.0, y - 9.0, 26.0, 18.0, c(C::BirdEdge), 1.8),
            Shape::FillEllipse(x + 5.0, y - 16.0, 14.0, 14.0, c(C::BirdBody)),
            Shape::Ellipse(x + 5.0, y - 16.0, 14.0, 14.0, c(C::BirdEdge), 1.8),
            Shape::Poly(vec![(x + 18.0, y - 11.0), (x + 26.0, y - 8.5), (x + 18.0, y - 6.0)], Some(c(C::Beak)), Some((c(C::BirdEdge), 1.8)), true),
            Shape::FillEllipse(x + 12.0, y - 12.5, 4.0, 4.0, eye),
            Shape::Arc(x - 10.0, y - 10.0 - flap, 16.0, 12.0, 200.0, 140.0, c(C::BirdEdge), 1.8),
        ];
        for s in &shapes {
            draw_shape(pm, s, tf);
        }
        if let Some(drop) = carrying {
            let color = if hc { c(C::BirdEdge) } else if drop { c(C::Water) } else { c(C::Fruit) };
            let s = if drop { Shape::FillEllipse(x - 5.0, y + 9.0, 11.0, 13.0, color) } else { Shape::FillEllipse(x - 5.0, y + 9.0, 12.0, 12.0, color) };
            draw_shape(pm, &s, tf);
        }
    }
}

fn paint(c: [u8; 3]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], 255);
    p.anti_alias = true;
    p
}

fn stroke(width: f32) -> Stroke {
    Stroke { width, line_cap: LineCap::Round, ..Stroke::default() }
}

fn ellipse(x: f32, y: f32, w: f32, h: f32) -> Option<tiny_skia::Path> {
    PathBuilder::from_oval(Rect::from_xywh(x, y, w, h)?)
}

/// An arc of the ellipse in a box, as .NET draws it: angles in degrees, clockwise from three o'clock.
fn arc(x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> Option<tiny_skia::Path> {
    let (cx, cy, rx, ry) = (x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0);
    let mut pb = PathBuilder::new();
    let steps = 24;
    for i in 0..=steps {
        let a = (start + sweep * i as f32 / steps as f32).to_radians();
        let (px, py) = (cx + rx * a.cos(), cy + ry * a.sin());
        if i == 0 { pb.move_to(px, py) } else { pb.line_to(px, py) }
    }
    pb.finish()
}

fn draw_shape(pm: &mut Pixmap, s: &Shape, tf: Transform) {
    match s {
        Shape::FillEllipse(x, y, w, h, c) => {
            if let Some(p) = ellipse(*x, *y, *w, *h) {
                pm.fill_path(&p, &paint(*c), FillRule::Winding, tf, None);
            }
        }
        Shape::Ellipse(x, y, w, h, c, width) => {
            if let Some(p) = ellipse(*x, *y, *w, *h) {
                pm.stroke_path(&p, &paint(*c), &stroke(*width), tf, None);
            }
        }
        Shape::FillRect(x, y, w, h, c) => {
            if let Some(r) = Rect::from_xywh(*x, *y, *w, *h) {
                pm.fill_rect(r, &paint(*c), tf, None);
            }
        }
        Shape::Rect(x, y, w, h, c, width) => {
            if let Some(r) = Rect::from_xywh(*x, *y, *w, *h) {
                let p = PathBuilder::from_rect(r);
                pm.stroke_path(&p, &paint(*c), &Stroke { width: *width, ..Stroke::default() }, tf, None);
            }
        }
        Shape::Line(x1, y1, x2, y2, c, width) | Shape::DashLine(x1, y1, x2, y2, c, width) => {
            let mut pb = PathBuilder::new();
            pb.move_to(*x1, *y1);
            pb.line_to(*x2, *y2);
            if let Some(p) = pb.finish() {
                let mut st = stroke(*width);
                if matches!(s, Shape::DashLine(..)) {
                    st.dash = StrokeDash::new(vec![4.0, 3.0], 0.0);
                    st.line_cap = LineCap::Butt;
                }
                pm.stroke_path(&p, &paint(*c), &st, tf, None);
            }
        }
        Shape::Poly(points, fill, edge, closed) => {
            let mut pb = PathBuilder::new();
            for (i, (x, y)) in points.iter().enumerate() {
                if i == 0 { pb.move_to(*x, *y) } else { pb.line_to(*x, *y) }
            }
            if *closed {
                pb.close();
            }
            if let Some(p) = pb.finish() {
                if let Some(f) = fill {
                    pm.fill_path(&p, &paint(*f), FillRule::Winding, tf, None);
                }
                if let Some((c, w)) = edge {
                    let st = Stroke { width: *w, line_cap: LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Stroke::default() };
                    pm.stroke_path(&p, &paint(*c), &st, tf, None);
                }
            }
        }
        Shape::Arc(x, y, w, h, start, sweep, c, width) => {
            if let Some(p) = arc(*x, *y, *w, *h, *start, *sweep) {
                pm.stroke_path(&p, &paint(*c), &stroke(*width), tf, None);
            }
        }
        Shape::Pond(x, y, w, h, top, water, edge, dashed) => {
            // The water, only inside the bank: drawn as a mask of the ellipse, filled from the level down.
            let Some(oval) = ellipse(*x, *y, *w, *h) else { return };
            let Some(mut mask) = tiny_skia::Mask::new(pm.width(), pm.height()) else { return };
            mask.fill_path(&oval, FillRule::Winding, true, tf);
            if let Some(r) = Rect::from_xywh(*x, *top, *w, (y + h - top).max(0.01)) {
                pm.fill_rect(r, &paint(*water), tf, Some(&mask));
            }
            let line = if *dashed { Shape::DashLine(*x, *top, x + w, *top, *edge, 1.5) } else { Shape::Line(*x, *top, x + w, *top, *edge, 1.5) };
            let mut st = stroke(1.5);
            st.line_cap = LineCap::Butt;
            if let Shape::Line(x1, y1, x2, y2, c, _) | Shape::DashLine(x1, y1, x2, y2, c, _) = &line {
                let mut pb = PathBuilder::new();
                pb.move_to(*x1, *y1);
                pb.line_to(*x2, *y2);
                if *dashed {
                    st.dash = StrokeDash::new(vec![4.0, 3.0], 0.0);
                }
                if let Some(p) = pb.finish() {
                    pm.stroke_path(&p, &paint(*c), &st, tf, Some(&mask));
                }
            }
        }
        Shape::Leaf(pts, fill, edge, width) => {
            if pts.len() < 7 {
                return;
            }
            let mut pb = PathBuilder::new();
            pb.move_to(pts[0].0, pts[0].1);
            pb.cubic_to(pts[1].0, pts[1].1, pts[2].0, pts[2].1, pts[3].0, pts[3].1);
            pb.cubic_to(pts[4].0, pts[4].1, pts[5].0, pts[5].1, pts[6].0, pts[6].1);
            pb.close();
            if let Some(p) = pb.finish() {
                if !matches!(fill, [0, 0, 0]) {
                    let mut f = paint(*fill);
                    f.set_color_rgba8(fill[0], fill[1], fill[2], 110);
                    pm.fill_path(&p, &f, FillRule::Winding, tf, None);
                }
                pm.stroke_path(&p, &paint(*edge), &stroke(*width), tf, None);
            }
        }
    }
}

/// The picture's pixels as plain RGBA, not premultiplied, for the window to show.
pub fn rgba(pm: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pm.data().len());
    for p in pm.pixels() {
        let c = p.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}

/// The flap of the bird's wing at a moment of its flight, in base units.
pub fn flap(seconds: f64) -> f32 {
    (seconds * 12.0).sin() as f32 * 6.0
}

/// The colors to use: high contrast wins, then dark or light.
pub fn colors_for(dark: bool, high_contrast: Option<([u8; 3], [u8; 3])>) -> Colors {
    match high_contrast {
        Some((window, text)) => Colors::HighContrast { window, text },
        None if dark => Colors::Dark,
        None => Colors::Light,
    }
}

/// The fonts the words are drawn in: regular and bold, as font file bytes (Segoe UI on Windows).
pub struct Fonts {
    regular: ab_glyph::FontVec,
    bold: ab_glyph::FontVec,
}

impl Fonts {
    pub fn new(regular: Vec<u8>, bold: Vec<u8>) -> Option<Self> {
        Some(Self { regular: ab_glyph::FontVec::try_from_vec(regular).ok()?, bold: ab_glyph::FontVec::try_from_vec(bold).ok()? })
    }

    /// The first pair of fonts found among the files given (regular, bold), read from disk.
    pub fn load(pairs: &[(&str, &str)]) -> Option<Self> {
        pairs.iter().find_map(|(r, b)| Self::new(std::fs::read(r).ok()?, std::fs::read(b).ok()?))
    }

    fn font(&self, bold: bool) -> &ab_glyph::FontVec {
        if bold { &self.bold } else { &self.regular }
    }
}

/// The size of label type at the base size, in pixels: regular, and bold for the backed labels.
const TYPE: f32 = 12.5;
const BOLD_TYPE: f32 = 15.5;

fn text_width(font: &ab_glyph::FontVec, px: f32, text: &str) -> f32 {
    use ab_glyph::{Font, ScaleFont};
    let f = font.as_scaled(px);
    let mut w = 0.0;
    let mut last = None;
    for c in text.chars() {
        let id = f.glyph_id(c);
        if let Some(l) = last {
            w += f.kern(l, id);
        }
        w += f.h_advance(id);
        last = Some(id);
    }
    w
}

/// The words cut to fit a width, with "..." on the end when they had to be cut.
fn fit(font: &ab_glyph::FontVec, px: f32, text: &str, width: f32) -> String {
    if text_width(font, px, text) <= width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let t: String = chars.iter().collect::<String>().trim_end().to_owned() + "...";
        if text_width(font, px, &t) <= width {
            return t;
        }
    }
    "...".to_owned()
}

fn draw_text(pm: &mut Pixmap, font: &ab_glyph::FontVec, px: f32, text: &str, x: f32, top: f32, color: [u8; 3]) {
    use ab_glyph::{Font, ScaleFont, point};
    let f = font.as_scaled(px);
    let baseline = top + f.ascent();
    let mut pen = x;
    let mut last = None;
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let stride = pm.width() as usize;
    let data = pm.data_mut();
    for c in text.chars() {
        let id = f.glyph_id(c);
        if let Some(l) = last {
            pen += f.kern(l, id);
        }
        let glyph = id.with_scale_and_position(px, point(pen, baseline));
        pen += f.h_advance(id);
        last = Some(id);
        let Some(outline) = font.outline_glyph(glyph) else { continue };
        let bounds = outline.px_bounds();
        outline.draw(|gx, gy, cov| {
            let (x, y) = (bounds.min.x as i32 + gx as i32, bounds.min.y as i32 + gy as i32);
            if x < 0 || y < 0 || x >= w || y >= h || cov <= 0.0 {
                return;
            }
            let i = (y as usize * stride + x as usize) * 4;
            let a = cov.min(1.0);
            // The picture is opaque, so blending straight onto it is the same with or without premultiplying.
            for k in 0..3 {
                data[i + k] = (data[i + k] as f32 * (1.0 - a) + color[k] as f32 * a).round() as u8;
            }
            data[i + 3] = 255;
        });
    }
}

impl Scene {
    /// Draws one label at a scale: centered in its width, cut with "..." when too long; a backed label sits on
    /// a plain box with a thin border, to the left of `x` (right_edge) or centered on `x` when `w` is negative.
    fn draw_label(&self, pm: &mut Pixmap, fonts: &Fonts, scale: f32, l: &Label, limit: f32) {
        let font = fonts.font(l.bold);
        let px = (if l.bold { BOLD_TYPE } else { TYPE }) * scale;
        if l.backed {
            let tw = text_width(font, px, &l.text);
            let x = if l.w < 0.0 {
                (l.x * scale - tw / 2.0).clamp(4.0 * scale, (limit * scale - tw - 8.0 * scale).max(4.0 * scale))
            } else {
                (l.x * scale - tw).max(2.0 * scale)
            };
            let y = l.y * scale;
            let lh = px * 1.3;
            let tf = Transform::identity();
            if let Some(r) = Rect::from_xywh(x - 4.0 * scale, y - 2.0 * scale, tw + 8.0 * scale, lh + 4.0 * scale) {
                pm.fill_rect(r, &paint(background(self.colors)), tf, None);
                pm.stroke_path(&PathBuilder::from_rect(r), &paint(ink(self.colors)), &Stroke { width: 1.2 * scale, ..Stroke::default() }, tf, None);
            }
            draw_text(pm, font, px, &l.text, x, y, l.color);
            return;
        }
        let text = fit(font, px, &l.text, l.w * scale - 4.0);
        let tw = text_width(font, px, &text);
        draw_text(pm, font, px, &text, l.x * scale + (l.w * scale - tw) / 2.0, l.y * scale, l.color);
    }

    /// Draws all the scene's words.
    pub fn draw_labels(&self, pm: &mut Pixmap, fonts: &Fonts, scale: f32) {
        for l in &self.labels {
            self.draw_label(pm, fonts, scale, l, self.width);
        }
    }

    /// Where the bird landed, in large type with a plain backing, while it stays a moment.
    pub fn draw_trip_label(&self, pm: &mut Pixmap, fonts: &Fonts, scale: f32, text: &str, (x, y): (f32, f32)) {
        let l = Label { text: text.to_owned(), x, y: y + 14.0, w: -1.0, bold: true, backed: true, color: ink(self.colors) };
        self.draw_label(pm, fonts, scale, &l, self.width);
    }
}
