# Money Grove

Grow your own way.

Money Grove is a budgeting app for Windows, made to work well with screen readers such as JAWS and NVDA as well as for sighted users. It leaves every choice in your hands, without shame or judgment.

- Accounts, bills, income, transfers and baskets (the envelope method)
- Overdraw warnings that count uncleared transactions
- Imports from PDF statements, CSV, OFX/QFX, QIF and Money Talks (.mtf) files
- Real recorded sounds alongside speech, with a second sound set for people with hearing difficulties
- Your data stays in files on your own computer

Current version: 5.0, rewritten in Rust. Versions up to 4.12 were written in C#; their code is in this repository's history and their releases are still on GitHub.

The full guide is in [app/README.txt](app/README.txt). Inside the app, press F1 for help and F2 for the read me.

## Building

- `core` is the budget itself: files, accounts, transactions, bills, baskets, imports and reports. Its checks run with `cargo test` in that folder.
- `app` is the Windows app, with wxDragon for its windows. `app/build.sh` builds `Money Grove.exe` and its installer from Linux, with MinGW-w64 and NSIS, into `app/out`.
- `patches` holds the copies of wxdragon-sys and prism-sys the app is built with.
