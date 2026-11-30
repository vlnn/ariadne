# Ariadne

Formerly Areas. The thread through the labyrinth: what there is to do, what you are doing, and where the time went.

A plain-file database of tasks, ideas and projects tagged by area, with an Alfred 6 panel on top.

## Install

Needs Alfred 6 with the Powerpack, and Rust (`cargo`) for the helper.

1. Download `Ariadne-<version>.alfredworkflow` from the repository's releases, or build it with `make package` (it lands in `dist/`); double-click it and Alfred imports it.
2. Open the panel once with `ari`. The first launch compiles the helper, which takes about a minute; the list says so meanwhile.
3. Alfred clears hotkeys on import: give the three hotkey objects a key if you want them (open, open with a filter, stop the clock).

Everything is optional after that: the data folder, when the day starts, tag aliases, nudges and the menu bar are in the workflow's configuration. [TESTING.md](TESTING.md) walks through every feature once.

## Data

Everything lives in one file, `items.edn`, in the folder set in the workflow configuration (default `~/ariadne`). One item per line:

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
| `:project` | on a task or idea: the id of the project item it belongs to |

Time lives in a second file, `journal.edn`; see "The clock" below. Reminders waiting live in `reminders.edn` and budgets in `budgets.edn`; see "Reminders" and "Budgets".

Keys the tool does not know (`:note`, `:url`, anything) are kept as they are. Edit the file by hand whenever you like.

## Capture syntax

`Renew passport #admin #home due:2026-12-15 !today`

- `#area` tags an area (several allowed)
- `!idea`, `!project` set the kind (default is a task)
- `due:YYYY-MM-DD`, `due:today`, `due:tomorrow`, `due:+3`
- `!today` puts it straight on today's list
- `^project` puts it in a project, named by any part of the project's text: `^shed`

The same `#area` and `!kind` markers filter the panel, where `#` matches from the start of an area's name: `#w` shows `#work`, `#week` and every other area beginning with w, and `#home #w` shows any of those. Plain words must all appear in the text. In a captured line the area is taken as typed.

## Alfred

`ari` ↩ opens a panel inside Alfred: a search line, the list under it, and on the right the selected item above an overview of the whole collection (today, due, open, done this week, open items per area). Type `?` there for the built-in help.

**The line only searches.** With nothing typed the list is today's open picks, then suggestions.

| Type | Lists |
|---|---|
| words, `#area`, `!idea`, `!project` | open items that match; `#w` matches every area starting with w, and several `#` mean any of them |
| `^project` | that project and its tasks; any part of the project's name will do |
| `+today` | everything picked for today, finished ones included |
| `+all` | every open item |
| `+sug` | suggestions only |
| `+done` | finished items, newest first |

A bare symbol lists what it can become: `#` every area with its open count, then every open item; `^` every project with its progress, then what is inside projects (with a single project, that project itself and its tasks); `!` the kinds; `+` the lists. A partly typed one (`#w`, `^sh`, `+d`) lists what fits. ↩ on such a row puts it in the line, keeping whatever else was typed.

When the line is plain text, the last row is **Capture: …** with a preview of how it parses; ↩ on it adds the item.

| Key | |
|---|---|
| ↑ ↓ | move through the list |
| ↩ | menu for the selected item: start (or stop) the clock, put on / take off today's list, done / reopen, drop, edit, copy its text, everything listed… |
| ⇧↩ (or ⌘⇧↩) | menu for everything listed: the same in bulk, each entry with its count, then Edit all…, Copy their text, PDF / Markdown / Org exports, and the board, timeline and stats of exactly these items |
| ⌃[ (or ⌘.) | from a menu, an edit, the help or a view one step back to the list |
| ⎋ | closes the panel from anywhere; Alfred keeps this key to itself |

While an item's menu is open, the right pane shows that item's own numbers: its time today, this week and in all, its last seven days, and for a project the time on each of its tasks.

In a menu the first entry is the usual one, so ↩ ↩ does it; typing narrows the entries. After an action the panel returns to the search it came from and says what happened in the bottom line. The line's placeholder always says what typing does where you are.

### Areas and projects

An **area** is a tag that never finishes (`#home`, `#work`); everything is grouped by areas. A **project** is an item of its own (`Rebuild shed !project #home`) that can be finished, and tasks and ideas can belong to it.

- **Add a task to a project:** put `^` and any part of the project's name on the line when you capture it: `Buy timber ^shed`. With no `#area` of its own the task takes the project's areas. The capture row names the project before you press ↩; a marker that matches no project is refused, so make the project first.
- **Move an existing task:** ↩, Edit…, and add, change or delete the `^marker` in the line. For several at once: ⇧↩, Edit all…, `^shed`, or `^none` to take them out.
- **See a project:** `^shed` in the search lists the project and its open tasks; `^shed +done` the finished ones; `^shed +all`, stats, board, timeline and time all take it as a filter. A project's own menu has "Its tasks…", which does that search for you.
- **Find projects:** `!project` lists the projects themselves, each with "3 of 7 done"; a project's details add the time logged on its tasks.

The link is by id, so renaming a project keeps its tasks.

### The clock

Time is logged by switching, as in tally: starting anything ends whatever was running, so there is no timer to remember.

- **On an item:** ↩ ↩. "Start the clock" is the first entry of an item's menu and says what it will end (`from now · ends mail at 15:00`). Starting also puts the item on today's list. On the running item the first entry is "Stop the clock". Marking the running item done or dropping it stops the clock too.
- **On anything else:** type it. Words that are no item end the list with "Start the clock: coffee"; a free line logged in the last 30 days is offered as "Resume: coffee". `#tags` on a free line count as areas. A line that is exactly an item's text starts that item.
- **Back then:** a time or a span at the end of the line starts the clock in the past: `mail 14:30`, `coffee -20m`, `-1h30m long lunch`. It works on items too: search `tap 14:05`, ↩ ↩. A time that has not happened yet is refused.
- **Stopping:** with nothing typed, the running task is the first row and ↩ on it stops it; the task before it is the second row, so switching back is two keys. The workflow also has a stop hotkey that works without opening the panel; Alfred clears hotkeys on import, so give it a key once.
- **Seeing it:** the right pane shows what runs and how much is logged today, refreshed every half minute while the panel is open, and time per area today under the open counts. PDF, Markdown and Org exports end with the week's time for the areas they list. `stats` leads with time today and this week for whatever its filter lists. An item's details show its time today and in all.

The journal is `journal.edn` beside `items.edn`: one transition per line, either to an item (`:item "id"`), to a free line (`:line "coffee #break"`) or to nothing (`:stop true`). Blocks, totals and what is running are all read from that, so nothing stored can disagree with anything else. **Day starts at** in the configuration (default `00:00`) decides which day the small hours belong to, for the clock and for "today" alike.

`ariadne import-tally /path/to/tally.db` copies tally's transitions into the journal, linking each line whose text is an item's to that item. It needs the `sqlite3` command that macOS ships, leaves tally.db untouched, and can be run again without doubling anything.

**Unclaimed time.** When nothing has run for 15 minutes since a stop today, the list starts with "Unclaimed 0:45 since 10:30". Then:

- "Start the clock" on an item or a line means from now; the last entry or row under it, "… since 10:30", claims the whole gap.
- Between the two, "… since 10:42 · since the display came on" claims from the last time the screen woke inside the gap, when there was one. That comes from `pmset -g log`, read only when such a row is about to be shown and kept for a minute.
- A comma makes the line a split that fills the gap in order: `lunch 30, hallway chat 25, review pr 212`. Every part but the last carries a length (`30`, `30m`, `1h`, `1h30m`); the last keeps running, so `review pr 212` is a name. Parts longer than the gap are refused, and so is a split while something runs. A part that is an item's text is logged on that item.

**Editing blocks.** The `time` view lists blocks; ↩ on one opens its edit list, where what you type is the edit and the row says what it will do before you press ↩:

```
start 11:30       Start call at 11:30 instead of 11:05     later leaves the time untracked, earlier takes from what was before
end 13:30         End call at 13:30 instead of 13:40       earlier leaves a gap, later moves the next start
delete            Delete call · 13:10–13:40 becomes untracked
inbox zero #work  Rename mail to inbox zero #work          free lines only; an item is renamed by editing the item
```

**Retagging.** ⇧↩ in the `time` view takes a change of tags for every block listed: `#area` adds it to their free lines, `-#area` removes it, and the row says how many blocks change before you press ↩. So `time`, `yesterday`, ⇧↩, `#work` tags a day, and `time`, `month coffee`, ⇧↩, `#break -#work` retags a task. Blocks logged on items are left alone and counted in the row's note: an item's areas change by editing the item. Tag aliases apply, and `undo` takes a retagging back.

An edit that cannot be done (a start before the block in front, an end past the one after, a time that has not happened) is one row saying why. Type `undo` in the list and ↩ takes back the last edit or claim, then the one before; `undo.edn` keeps the last 30.

**Tag aliases.** `w=work, l=lexer` in the configuration spells short tags out as they are written: `mail #w` is logged as `mail #work`, and an item captured with `#w` lands in `#work`. The tally import applies them too.

**Nudges.** Type `nudges` in the list and ↩ turns them on (↩ again turns them off): every 15 minutes between 09:00 and 19:00 on weekdays, a notification says what the clock thinks you are doing. They are not on until you do this once, and tally's own nudges keep coming until you turn those off in tally.

While they are on, the `nudges` row says whether one would come at this moment and why not: outside the hours, the Mac idle for longer than the interval, or the clock changed less than an interval ago. All of Ariadne's notifications (nudges, the quick list's answers, the stop hotkey, a fired reminder) are posted by Alfred itself, so they need only Alfred's own permission under System Settings › Notifications. If none arrive although the row says one would: check that permission, and that `launchctl print gui/$(id -u)/me.vlnn.ariadne.nudge` knows the agent.

```
Still on parser · 0:42? Ignore to keep it.
Nothing running since 13:40. Ignore if you're away.
Nothing logged today. Open Ariadne to start.
```

Ignoring a nudge is the confirmation. One is skipped when you switched less than an interval ago, when there has been no key press or mouse move for an interval, and outside the hours. **Nudge every**, **Nudge between** and **Nudge on weekends** in the configuration change that; turn nudges off and on again after changing the interval. Underneath, a launchd agent (`~/Library/LaunchAgents/me.vlnn.ariadne.nudge.plist`) asks Alfred to run the workflow's `nudge` trigger; the first time, macOS asks whether `osascript` may control Alfred.

**The menu bar.** With [SwiftBar](https://swiftbar.app) installed, type `bar` in the list and ↩ writes `ariadne.30s.sh` into its plugin folder. The menu bar then shows the running task and its time; its menu stops it, resumes the last few tasks, and opens Ariadne. With nothing running inside **Nudge between**, it counts unclaimed time up the **Unclaimed ladder** (`15,30,45,60` minutes):

| From | Menu bar | And |
|---|---|---|
| 15 min | `15m unclaimed`, grey | |
| 30 min | yellow | a Tink (**Unclaimed sounds** `no` turns it off) |
| 45 min | orange | a notification: `45 min unclaimed since 10:30` |
| 60 min | red, until claimed | the notification once more |

Each step rings once per gap, and not while you are away from the keyboard. The plugin carries the settings, so run `bar` again after changing them. It refreshes every 30 seconds.

### Budgets

A budget is time you mean to give something every day, week or month:

```
budget week #lexer 10h        Budget #lexer: 10:00 a week        2:30 logged this week so far
budget day ^shed 45m          a project: its own blocks and its tasks'
budget month deep work 20h    words: every block whose task holds them all
budget #lexer 8h              no period means a week · the same period and target replaces
budget week #lexer 0          Remove the budget on #lexer a week
```

The length comes last (`10h`, `45m`, `1h30m`, `1h 30m`). What comes before it is read like a filter in `time`: `#area` (by prefix, so `#w` is every area starting with w), `^project`, or words. Nothing ties a block to a budget in the files; the time is counted when it is shown, so a budget added on Friday already holds Monday's work, and retagging a block moves its time.

`budget` alone lists them with what is logged so far in the running day, week or month. ↩ on one brings its line back to change the length. The glance shows them as meters above the timeline: a day shows its day, week and month budgets, a week its week and month ones, a month its month ones, each for the period that holds what the page shows. A meter wears its area's colour and is ticked once the budget is met. Budgets repeat by themselves; there is nothing to plan each week. They live in `budgets.edn`, one per line, and `ariadne budget` prints them in a terminal.

`budget` as the first word is taken when the line ends in a length; `budget review for the board` is still an item, under a row saying what a budget would need.

### Reminders

A time as the **first** word makes a reminder instead of an item or a clock start:

```
+15m stop the work        Remind 15:15: stop the work        in 15 min · in big letters then
21:00 stand up            Remind 21:00: stand up             in 6:00
9PM go out                Remind 21:00: go out
9:00 standup              Remind tomorrow 09:00: standup     (9:00 has passed today)
```

`+15`, `+15m`, `+15 min`, `+2h`, `+1h30m`, `+1 hour 30 min` count from now, a bare number being minutes; `+30s` and `+1m30s` count to the second. `21:00`, `9pm`, `9:30PM` are today's, or tomorrow's when already past. When it is due Alfred shows the text in Large Type across the screen, and a notification from Alfred stays behind. A reminder on the minute survives sleep and shows on wake; one with seconds is a countdown that launchd can miss if the Mac sleeps through it.

A repeat word with a time after it repeats; without the time it is still an ordinary line (`daily standup` is an item):

```
daily 9:00 standup                   Remind daily 09:00: standup
weekdays 18:30 stop the work         Remind weekdays 18:30: stop the work
weekends 10:00 call mum
mon,thu 19:00 gym                    also mon+thu, mon thu, monday, wed
every 45m drink water                every 2h, every 90 min, every 90, every 30s
every 45m drink water until 18:00    until a time, a day (fri) or a date (2026-12-24)
```

`until` means the nearest coming one: `until 18:00` is today's if still ahead, else tomorrow's; `until fri` is the end of the coming Friday. Without it a repeat runs until stopped. Daily and weekday repeats fire on the clock and catch up on wake; `every` counts from when it was set, round the clock, and skips what falls in sleep.

`reminders` (or `rem`) in the line lists every reminder waiting, next first, and words after it narrow the list. With nothing typed, the list also shows one-shot reminders and repeats due within the hour, under the running task. ↩ on a ⏰ row opens its menu:

| Entry | Does |
|---|---|
| Edit… | what you typed comes back into the line; ↩ on "Replace with …" swaps it in, ⌃[ cancels |
| Cancel it | a one-shot is gone |
| Skip the next one | a repeat stays quiet once, then carries on |
| Stop it | a repeat is gone |
| Stop all N with this text | when several reminders say the same |
| Show it now | a test in Large Type; the schedule is untouched |

⇧↩ on the `reminders` list offers to stop everything listed, so `rem water` ⇧↩ ↩ stops every water reminder. The SwiftBar menu has a Reminders submenu whose entries open that list. `ari +15m tea` ↩ sets a reminder without opening the panel, and so does `ariadne remind +15m tea` in a terminal; `ariadne remind` alone prints what is waiting.

A time **last** is still a backfill (`standup 9:30` starts the clock back then), so a time in the future there says to put it first. `rem` and `reminders` as the first word are taken by the list, and a line that starts with a time cannot be captured as an item.

Underneath, reminders waiting are lines in `reminders.edn` beside the other files, and each has a launchd agent (`~/Library/LaunchAgents/me.vlnn.ariadne.remind.<id>.plist`) that asks Alfred to run the workflow's `remind` trigger: once, on its calendar, or every so long. The agent is removed when a one-shot fires, when a repeat ends, and when either is cancelled. Deleting a line from `reminders.edn` by hand is safe: its agent removes itself the next time it fires.

### Editing

**Edit…** in an item's menu brings the item into the line as it would be captured: `Fix tap #home !project due:2026-12-04 !today`. Change anything, ↩ saves, ⌃[ cancels. What is not in the line is removed: no `due:` means no due date, no `#area` means the inbox.

**Edit all…** in the ⇧↩ menu takes a change instead of a whole item, applied to everything listed: `#area` adds an area, `-#area` removes one, `!idea` / `!project` / `!task` set the kind, `due:+3` or `due:2026-12-24` set the due date, `due:none` clears it, `!today` puts them on today's list. The row under the line says what will change on how many items before you press ↩. So "list all ideas and move some": `!idea`, ⇧↩, Edit all…, `#someday -#inbox`.

### Views

Type the name of a view and it is a row: first when typed whole, after the matching items when typed roughly. ↩ opens it; inside, the line filters what it shows, and ⌃[ returns to the list with that filter.

| View | Shows |
|---|---|
| `help` or `?` | the keys, the filters and the views as rows; typing narrows them. `? undo` or `help undo` in the list shows the help on that word above the usual rows, without opening the view; a line no help explains, like `help sara with jokes`, is simply offered as a new item |
| `stats` | the list stays, and the right pane becomes bars for what is listed: open by area, by kind and by due date, done per week over six weeks, and the five oldest open items |
| `board` | areas side by side as columns, each with its open items; today's picks and overdue items are marked |
| `timeline` | weeks across (two back, this one, three ahead, plus Earlier and Later), areas down: what was done when and what is due when; undated items are counted beside the area |
| `glance` | where the time went, drawn (see below); `ribbon`, its old name, still opens it |
| `time` | the clock's blocks, newest first, with time by area and by task in the right pane; the first word of the line picks the window (see the glance's window words), the rest filters; ↩ on a block edits it |

**The glance** is one page for a day, a week or a month, drawn over the list:

- **A day** leads with the total logged, then the time left untracked between blocks and what is running. Under it is one timeline from 06 to 22 (wider when you worked earlier or later) with every block at its exact minutes, a mark at the present, and a hatch on blocks logged more than ten minutes after they started. Then bars by area, by project and by task, and the list of blocks.
- **A week** is a timeline per day on shared hours with each day's total, an average per logged day, and the same bars.
- **A month** is a calendar: each day shaded in five steps by its share of the fullest day, with its hours, a total per week at the end of each row, and the bars under it.

Colours belong to areas, not to ranks: the eight areas (or untagged lines) with the most time ever logged keep one colour each on every page and under every filter, and the rest share grey. A task's bar and a project's bar wear the colour of their area. Pointing at a block or a calendar day says what it is. The page takes Alfred's theme background, and a glance that includes the present redraws itself every minute.

The first word of the line picks the window and the rest filters, as in `time`: `week #work`, `month lexer`.

The page itself cannot be selected in, so ↩ in the glance lists the same window's blocks in the `time` view, where ↩ on a block changes its start or end, deletes it or renames a free line. ⌃[ there returns to the glance; after an edit, type `glance` again to see it redrawn.

| Word | Window |
|---|---|
| `today`, `yesterday`, `-3`, `2026-11-27` | a day: today, yesterday, three days back, that date |
| `week`, `lastweek`, `2026-W47` | a week, Monday to Sunday; the last form is the ISO week |
| `month`, `lastmonth`, `2026-10` | a month |

⌥↑ and ⌥↓ (also ⌃, and ⌃.) step one day, week or month earlier or later, whichever the line shows, by rewriting that first word; they work in `time` too and never go past the present.

The ⇧↩ menu has them as "… of these", which open them on the current search. Board, timeline and glance are drawn in a web view over the list; they scroll with the trackpad, and narrowing the filter is the keyboard way to see less.

The workflow has two hotkeys for the panel. The first opens it empty. The second opens it with **Second hotkey's filter** (default `#w`) and a space already in the line, so the list starts narrowed and whatever you type after it is searched, captured or clocked inside that filter: a new item typed there gets the area, and so does a free line you start the clock on. Alfred clears hotkeys on import, so give each a key once.

**Without the panel.** `ari` followed by text lists, in Alfred's own results, the same rows the panel would show for that line, and ↩ acts at once with a notification as the answer:

| Row | ↩ |
|---|---|
| Capture, Start the clock, the claims, Remind, Budget, Stop, undo | does it |
| an existing item | starts the clock on it, from the time in the line if there is one (`ari passport -10m`) |
| a choice (`#`, `^`, a budget) | completes the line |
| a view, a reminder, "Open Ariadne" | opens the panel there |

⌘↩ on any row opens the panel with the line as typed. Menus, edits and views live in the panel only. `ari` and ↩ with nothing typed opens the panel as before. The keyword is set in the workflow's configuration; the separate `cap` keyword is gone.

Suggested lists, in order: items picked on an earlier day and not finished, items overdue or due within 3 days, then the oldest open item of every area that has nothing on today's list yet.

Exports land in `<data folder>/export/`. If "PDF send command" is set in the configuration, the PDF path is appended to it and the command is run instead of opening the file.

## The helper

`rust/` holds the `ariadne` binary that does all the work; the panel only displays its answers. Rust must be installed: the first launch after an install or update compiles the helper with `cargo build --release` into Alfred's cache folder for this workflow, which takes about a minute. Until it is ready the list says so, and typing never starts a build, so Alfred stays responsive.

`ariadne.alfredui/scripts/ariadne` is the wrapper every call goes through. It installs the built helper as `ariadne-<version>` by renaming a fresh copy into place, passes the helper's answer on only when it exited cleanly, and otherwise shows the reason in the panel's bottom line.

The helper also works from a terminal:

```sh
cd rust && cargo install --path .
ariadne add "Call the bank #admin !today"
ariadne list +today
ariadne export org "#home #work"
ariadne clock start mail "#work" 14:30
ariadne clock
ariadne clock stop
ariadne undo
ariadne remind +15m tea
ariadne remind
```

It reads `ariadne_dir`, `day_starts`, `pdf_font`, `pdf_page` and `pdf_command` from the environment.

## Development

```sh
cd rust && cargo test
```

runs the unit tests of the helper, `tests/wrapper.rs`, which drives the wrapper script with a stand-in for cargo, `tests/leave.rs`, which checks going back through the built helper, `tests/clock.rs`, which drives the clock commands and the tally import (the import test skips itself where there is no `sqlite3`), and `tests/remind.rs`, which sets and fires reminders against a scratch home folder. The wrapper's `version=` line must match `Cargo.toml`; that test fails when they drift. [TESTING.md](TESTING.md) is the checklist for what only Alfred can show.

`make test` runs the tests, `make ui` regenerates the UI files from `tools/build_ui.py` (edit that, not the JSON), and `make package` syncs the version from `rust/Cargo.toml` and this README into `info.plist` and zips the workflow. `make check` says whether the version is the same everywhere it is written.

**CI and releases.** `.github/workflows/ci.yml` runs on every push and pull request: the helper's tests on Linux and macOS, a release build on both, the release tools' own tests, a check that the generated UI files and `info.plist` are current, the Alfred UI checker, and `make package`, whose `.alfredworkflow` is kept as the run's artifact. Tests never touch launchd, notifications, SwiftBar or the power log: the helper's system commands go through `system.rs`, which is off under `cargo test` and when `ariadne_system=off` is set.

To release: bump the version in `rust/Cargo.toml` and in the wrapper's `version=` line, run `cargo build` (it updates `Cargo.lock`) and `make plist`, commit, then `git tag v<version>` and push the tag. CI refuses a tag that differs from the version, and otherwise publishes a GitHub release with the `.alfredworkflow` attached and the commit messages since the previous tag as its notes.

The UI files under `ariadne.alfredui/` follow kobold's window: a multi-line search field whose line break is how ⇧↩ is caught, the list reused for menus, and a side pane filled from the selected row without a script. Behind the list sits a web view, transparent until the board or the timeline is drawn on it. `panel.rs` decides what each key does in each view; `charts.rs` builds the stats rows, `html.rs` the board and timeline pages, `edit.rs` the line an item is edited as and the change applied to a list, `project.rs` how a `^marker` finds its project and what belongs to one, `guide.rs` the help. The clock is `journal.rs` (transitions and the blocks read from them), `timewords.rs` (a time at either end of a line), `days.rs` (when a day starts and the named ranges), `clock.rs` (start, stop, totals, the tally import), `amend.rs` (what an edit of a block means, and why it may be refused), `undo.rs` (edits as batches that can be taken back), `gaps.rs` (unclaimed time and splits), `glance.rs` (the drawn day, week and month), `aliases.rs`, `nudge.rs` (when to nudge, what to say, the launchd agent) and `bar.rs` (the SwiftBar menu, the ladder and its alerts). `retag.rs` changes the tags of many blocks at once and `budget.rs` holds the budgets, with `panel/budgets.rs` for their rows and the glance's meters. Reminders are `repeats.rs` (the rule a reminder repeats by and what launchd is told), `remind.rs` (reading a line as a reminder, `reminders.edn`, firing, the agents) and `panel/reminders.rs` (their rows, menu and edit in the panel).
