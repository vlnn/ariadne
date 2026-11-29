# Areas

A plain-file database of tasks, ideas and projects tagged by area, with an Alfred 6 panel on top.

## Data

Everything lives in one file, `items.edn`, in the folder set in the workflow configuration (default `~/areas`). One item per line:

```clojure
[{:id "mx2889yj" :kind :task :status :open :text "Renew passport" :areas #{:admin} :created "2026-11-20" :due "2026-12-01"}
 {:id "mx2889ym" :kind :project :status :open :text "Rebuild garden shed" :areas #{:garden :home} :created "2026-11-22"}]
```

| Key | Values |
|---|---|
| `:kind` | `:task`, `:idea`, `:project` |
| `:status` | `:open`, `:done`, `:dropped` |
| `:areas` | set of keywords; untagged items go to `:inbox` |
| `:created`, `:due`, `:done` | `"YYYY-MM-DD"` |
| `:today` | the day the item was picked for; it is on today's list while that day is today |

Keys the tool does not know (`:note`, `:url`, anything) are kept as they are. Edit the file by hand whenever you like.

## Capture syntax

`Renew passport #admin #home due:2026-12-15 !today`

- `#area` tags an area (several allowed)
- `!idea`, `!project` set the kind (default is a task)
- `due:YYYY-MM-DD`, `due:today`, `due:tomorrow`, `due:+3`
- `!today` puts it straight on today's list

The same `#area` and `!kind` markers filter the panel, where `#` matches from the start of an area's name: `#w` shows `#work`, `#week` and every other area beginning with w, and `#home #w` shows any of those. Plain words must all appear in the text. In a captured line the area is taken as typed.

## Alfred

`areas` ↩ opens a panel inside Alfred: a search line, the list under it, and on the right the selected item above an overview of the whole collection (today, due, open, done this week, open items per area). Type `?` there for the built-in help.

**The line only searches.** With nothing typed the list is today's open picks, then suggestions.

| Type | Lists |
|---|---|
| words, `#area`, `!idea`, `!project` | open items that match; `#w` matches every area starting with w, and several `#` mean any of them |
| `+today` | everything picked for today, finished ones included |
| `+all` | every open item |
| `+sug` | suggestions only |
| `+done` | finished items, newest first |

When the line is plain text, the last row is **Capture: …** with a preview of how it parses; ↩ on it adds the item.

| Key | |
|---|---|
| ↑ ↓ | move through the list |
| ↩ | menu for the selected item: put on / take off today's list, done / reopen, drop, edit, copy its text, everything listed… |
| ⇧↩ (or ⌘⇧↩) | menu for everything listed: the same in bulk, each entry with its count, then Edit all…, Copy their text, PDF / Markdown / Org exports, and the board, timeline and stats of exactly these items |
| ⎋ (or ⌃[ or ⌘.) | from a menu or a view one step back to the list; from the list, close |

In a menu the first entry is the usual one, so ↩ ↩ does it; typing narrows the entries. After an action the panel returns to the search it came from and says what happened in the bottom line. The line's placeholder always says what typing does where you are.

### Editing

**Edit…** in an item's menu brings the item into the line as it would be captured: `Fix tap #home !project due:2026-12-04 !today`. Change anything, ↩ saves, ⎋ cancels. What is not in the line is removed: no `due:` means no due date, no `#area` means the inbox.

**Edit all…** in the ⇧↩ menu takes a change instead of a whole item, applied to everything listed: `#area` adds an area, `-#area` removes one, `!idea` / `!project` / `!task` set the kind, `due:+3` or `due:2026-12-24` set the due date, `due:none` clears it, `!today` puts them on today's list. The row under the line says what will change on how many items before you press ↩. So "list all ideas and move some": `!idea`, ⇧↩, Edit all…, `#someday -#inbox`.

### Views

Type the name of a view and it is a row: first when typed whole, after the matching items when typed roughly. ↩ opens it; inside, the line filters what it shows, and ⎋ returns to the list with that filter.

| View | Shows |
|---|---|
| `help` or `?` | the keys, the filters and the views as rows; typing narrows them |
| `stats` | the list stays, and the right pane becomes bars for what is listed: open by area, by kind and by due date, done per week over six weeks, and the five oldest open items |
| `board` | areas side by side as columns, each with its open items; today's picks and overdue items are marked |
| `timeline` | weeks across (two back, this one, three ahead, plus Earlier and Later), areas down: what was done when and what is due when; undated items are counted beside the area |

The same three are in the ⇧↩ menu as "Board of these", "Timeline of these" and "Stats of these", which open them on the current search. Board and timeline are drawn in a web view over the list; they scroll with the trackpad, and narrowing the filter is the keyboard way to see less.

`cap <line>` captures without opening the panel.

Suggested lists, in order: items picked on an earlier day and not finished, items overdue or due within 3 days, then the oldest open item of every area that has nothing on today's list yet.

Exports land in `<data folder>/export/`. If "PDF send command" is set in the configuration, the PDF path is appended to it and the command is run instead of opening the file.

## The helper

`rust/` holds the `areas` binary that does all the work; the panel only displays its answers. Rust must be installed: the first launch after an install or update compiles the helper with `cargo build --release` into Alfred's cache folder for this workflow, which takes about a minute. Until it is ready the list says so, and typing never starts a build, so Alfred stays responsive.

`areas.alfredui/scripts/areas` is the wrapper every call goes through. It installs the built helper as `areas-<version>` by renaming a fresh copy into place, passes the helper's answer on only when it exited cleanly, and otherwise shows the reason in the panel's bottom line.

The helper also works from a terminal:

```sh
cd rust && cargo install --path .
areas add "Call the bank #admin !today"
areas list +today
areas export org "#home #work"
```

It reads `areas_dir`, `pdf_font`, `pdf_page` and `pdf_command` from the environment.

## Development

```sh
cd rust && cargo test
```

runs the unit tests of the helper, `tests/wrapper.rs`, which drives the wrapper script with a stand-in for cargo, and `tests/leave.rs`, which checks what ⎋ does through the built helper. The wrapper's `version=` line must match `Cargo.toml`; that test fails when they drift. [TESTING.md](TESTING.md) is the checklist for what only Alfred can show.

The UI files under `areas.alfredui/` follow kobold's window: a multi-line search field whose line break is how ⇧↩ is caught, the list reused for menus, and a side pane filled from the selected row without a script. Behind the list sits a web view, transparent until the board or the timeline is drawn on it. `panel.rs` decides what each key does in each view; `charts.rs` builds the stats rows, `html.rs` the board and timeline pages, `edit.rs` the line an item is edited as and the change applied to a list, `guide.rs` the help.
