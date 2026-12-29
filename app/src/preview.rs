//! Words only this Rust Money Grove says (the rest come from the C# Money Grove's, in the core).

pub const HELP_OPENED: &str = "The help page is opening in your web browser.";
pub const HELP_MISSING: &str = "Money Grove couldn't find its help page. Installing Money Grove again puts it back.";

pub fn not_available(command: &str) -> String {
    format!("{command} isn't available here.")
}

pub const MENU_ONE_LINE_ROWS: &str = "Read each row as &one line";
pub const ONE_LINE_ROWS_ON: &str = "Each row is read as one line, with its columns together.";
pub const ONE_LINE_ROWS_OFF: &str = "Rows are in separate columns again.";

/// Printing opens the report in the browser, where Control P prints it.
pub const REPORT_OPENED_TO_PRINT: &str = "The report is open in your web browser. Press Control P there to print it.";
