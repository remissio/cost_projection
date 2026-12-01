# Cost Projection

A small native desktop app for keeping track of recurring income and costs. It shows what they add up to per day, month and year, and which payments are still due this month.

Built in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).

**Supported platforms:** Linux and Windows.

## Screenshots

**Overview**: totals per category and the share of income they take up.

![Overview](docs/screenshots/overview.png)

**Upcoming Transactions**: what is still due this month, and what has already been booked. The arrows step to earlier or later months.

![Upcoming Transactions](docs/screenshots/upcoming.png)

**Settings**: pick the currency, and edit, add, remove and reorder entries.

![Settings](docs/screenshots/settings.png)

*Screenshots show the sample data from [`src/fixtures/sample.json`](src/fixtures/sample.json).*

## Features

- **Overview**: daily, monthly and yearly totals for each category, each category's share of income, and what is left over once all costs are paid.
- **Upcoming Transactions**: the entries due in a month, split into still-to-come and already booked (anything due today counts as booked). It opens on the current month; the arrows above the table step back to past months or ahead to see what's coming.
- **Settings**: general settings such as the currency, above an editable table where you can add, remove and drag-to-reorder entries. Invalid input is flagged and never saved.
- **Your own categories**: give each entry any category name and mark it as credit (money in) or debit (money out). The overview creates a row, a breakdown table and a colour for every category it finds.
- **Any interval**: an entry can repeat every *n* months, e.g. `12` for a yearly domain renewal. All amounts are normalized to a monthly value.
- **Plain JSON storage**: edits are saved automatically. Changes made to the file outside the app are picked up while it runs.
- **Any currency**: pick one of the well-known currencies from a searchable list, choose *None* to show plain numbers, or *Other* to enter your own symbol and name. Amounts can be labelled with the symbol or the name. Well-known currencies use their usual number format (`$1,050.00`, `1.050,00 €`); custom ones use the German format (`1.050,00`). Input accepts the same format, with or without thousands separators.

## Installation

You need a recent Rust toolchain (edition 2024, Rust 1.85 or newer).

### Linux

```sh
git clone https://github.com/remissio/cost_projection.git
cd cost_projection
packaging/install.sh
```

The script runs `cargo install` and adds a *Cost Projection* entry to your application menu. To remove both:

```sh
packaging/install.sh --uninstall
```

### Windows

Prerequisites:

1. [Rust](https://rustup.rs) with the default MSVC toolchain (`x86_64-pc-windows-msvc`).
2. [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) with the *Desktop development with C++* workload, including a Windows 10 or 11 SDK. The SDK provides `fxc.exe`, the shader compiler used by release builds. If it is installed somewhere the build can't find, set `GPUI_FXC_PATH` to the full path of `fxc.exe`.

Then, in PowerShell:

```powershell
git clone https://github.com/remissio/cost_projection.git
cd cost_projection
powershell -ExecutionPolicy Bypass -File packaging\install.ps1
```

The script runs `cargo install` and adds a *Cost Projection* shortcut to the Start Menu. To remove both:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\install.ps1 -Uninstall
```

### Running without installing

```sh
cargo run --release
```

## Configuration

Your data is stored in:

| Platform | Location                                                                                       |
|----------|------------------------------------------------------------------------------------------------|
| Linux    | `$XDG_CONFIG_HOME/cost_projection/config.json`, usually `~/.config/cost_projection/config.json` |
| Windows  | `%APPDATA%\cost_projection\config.json`                                                        |

The file is created on first start. You can open it from inside the app or edit it by hand:

```json
{
  "show_currency_as": "Symbol",
  "currency": {
    "symbol": "€",
    "name": "Euro"
  },
  "costs": [
    {
      "title": "Rent",
      "change": -920.0,
      "interval": 1,
      "start_date": "01.03.2023",
      "category": "Cost",
      "type": "debit"
    }
  ]
}
```

| Field              | Meaning                                                                          |
|--------------------|----------------------------------------------------------------------------------|
| `show_currency_as` | `Symbol` or `Name`: how amounts are labelled. Optional, defaults to `Symbol`      |
| `currency`         | `symbol` and `name` of the currency, both free text and possibly empty. Optional, defaults to Euro (`€`) |

| Entry field  | Meaning                                                                       |
|--------------|-------------------------------------------------------------------------------|
| `title`      | Display name                                                                  |
| `change`     | Amount. The sign follows `type`: positive for credit, negative for debit       |
| `interval`   | Repeats every *n* months                                                      |
| `start_date` | First booking date (`DD.MM.YYYY`). The day of the month is the due day.       |
| `category`   | Any name. Entries with the same name are grouped together                     |
| `type`       | `credit` (money in) or `debit` (money out)                                    |

If the file can't be parsed, the app locks its UI until the file is fixed, so a broken file is never overwritten. A larger example is in [`src/fixtures/sample.json`](src/fixtures/sample.json).

## Development

```sh
cargo test
```

## License

[MIT](LICENSE)
