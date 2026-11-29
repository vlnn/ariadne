# Areas

A plain-file database of tasks, ideas and projects tagged by area, with an Alfred 6 window on top.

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

The same `#area` and `!kind` markers filter the window: `#home #work` shows items in either area, plain words must all appear in the text.

## Alfred

Everything happens on Alfred's own line after the keyword (default `areas`; shorten it in the configuration).

| Type | Shows |
|---|---|
| nothing | today's open picks, then suggestions |
| words, `#area`, `!idea`, `!project` | matching open items, then a row that captures the line as a new item |
| `today` / `sug` / `all` + optional filter | that list |
| `+ line` or `add line` | only the capture row, with a preview of how the line is parsed |
| `pdf` / `md` / `org` + optional scope and filter | an export row on top of the items it covers |
| `#` | every area with its open count; ⇥ completes |
| `window` | opens the dashboard window |

Two letters of a command word, or `#` plus the start of an area, offer a completion row; ⇥ accepts it.

| Key | On an item |
|---|---|
| ↩ | put it on today's list, or take it off |
| ⇧↩ | done, or reopen |
| ⌥↩ | drop |

After any of these Alfred comes back with the same line, so you can keep picking. Capture posts a notification; exports open the file.

`cap <line>` captures without listing anything. The window is still there (`areas window` or the hotkey) with ↑↓ for items, ⌥↑ ⌥↓ for areas, ↩ today, ⌘D done, ⌘⇧D drop, ⌘↩ capture, ⌘P / ⌘E / ⌘⇧E exports.

Suggested lists, in order: items picked on an earlier day and not finished, items overdue or due within 3 days, then the oldest open item of every area that has nothing on today's list yet.

Exports land in `<data folder>/export/`. If "PDF send command" is set in the configuration, the PDF path is appended to it and the command is run instead of opening the file.

## The helper

`rust/` holds the `areas` binary that does all the work; the window only displays its output. The first launch compiles it with `cargo build --release` into Alfred's cache folder for this workflow, so Rust must be installed. It also works from a terminal:

```sh
cd rust && cargo install --path .
areas add "Call the bank #admin !today"
areas list today
areas export org all "#home #work"
cargo test
```

It reads `areas_dir`, `pdf_font`, `pdf_page` and `pdf_command` from the environment.
