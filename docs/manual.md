# Ariadne user manual

Every chapter has an example and ends with the matching rows of the built-in help. Type `?` in the panel to see the help, or `? word` to see the help on one word above the list. ↩ on a help row opens its article, which says more and adds examples.

1. [The panel](#1-the-panel)
2. [Finding items](#2-finding-items)
3. [Capturing items](#3-capturing-items)
4. [Acting on one item](#4-acting-on-one-item)
5. [Acting on everything listed](#5-acting-on-everything-listed)
6. [Editing items](#6-editing-items)
7. [Areas and projects](#7-areas-and-projects)
8. [The clock](#8-the-clock)
9. [Unclaimed time](#9-unclaimed-time)
10. [Editing time: blocks, retagging, undo](#10-editing-time-blocks-retagging-undo)
11. [Views](#11-views)
12. [The glance and the time view](#12-the-glance-and-the-time-view)
13. [Budgets](#13-budgets)
14. [Reminders](#14-reminders)
15. [Nudges and the menu bar](#15-nudges-and-the-menu-bar)
16. [Without the panel](#16-without-the-panel)
17. [Configuration](#17-configuration)
18. [Your data](#18-your-data)
19. [The demo](#19-the-demo)

---

## 1. The panel

`ari` ↩ opens the panel: a line to type in, the list under it, and a pane on the right. The pane shows the selected item and, under it, an overview with today's items, due items, open items per area and time logged.

| Key | Does |
|---|---|
| ↑ ↓ | move through the list; ↑ on the first row goes to the last |
| ↩ or → | menu for the selected row; in a menu, do the selected entry; in `next`, start the clock on the selected item |
| ⌘↩ | capture the line as a new item, whatever row is selected |
| ⌥↩ | start the clock on the line, whatever row is selected |
| ⌘D ⌘T ⌘E ⌘K | on an item: mark done or reopen, put on or take off today's list, edit, drop |
| ⌘⇧↩ | menu for everything listed |
| ← | one step back, like ⌃[; in the list it does nothing. ← and → do not move the cursor in the line, but they do in the field of Edit… (chapter 6) |
| ⌃[ or ⌘. | one step back: from a menu, an edit, the help or a view to where it was opened |
| ⌥↑ ⌥↓ or ⌃, ⌃. | in the glance and the time view: one day, week or month earlier or later |
| ⎋ | close the panel from anywhere; in the field of Edit… it cancels the edit. ⌃[ goes one step back |

The ⌘ keys and ⌥↩ are defaults: each is a setting (chapter 17), for when another app already takes the key. The panel's hints and its help name the keys as you set them; this manual names the defaults.

In a menu the first entry is the usual choice, so ↩ ↩ does the common thing. Typing in a menu narrows its entries. The line's placeholder says what typing does where you are, and the bottom line says what just happened.

**Example:** `ari` ↩, then ↓ ↓ ↩ ↩ starts the clock on the third item.

> Help: `⌃[`, `keys of your own`

## 2. Finding items

The line only searches; it never changes anything until you press ↩. With nothing typed, the list shows today's open picks. Under them one row, **Next: N waiting**, counts the suggestions and names the first, and ↩ on it opens `next` (chapter 11). The suggestions are:

- items picked on an earlier day and not finished
- items that are overdue or due within 3 days
- the oldest open item of each area that has nothing on today's list

`+sug` lists them in the search, where ↩ opens an item's menu as usual.

| Type | Lists |
|---|---|
| words | open items whose text holds every word |
| `#area` | items in every area that starts with it. `#w` matches `#work` and `#week`, and several `#` match any of them |
| `!idea` `!project` `!task` | only that kind. `!i` `!p` `!t` for short |
| `^project` | that project and its tasks |
| `!fri` `!week` `!tomorrow` `!+3` `!2026-12-24` | items due on that day or before it, overdue ones included. `due:fri` is the long form |
| `!today` | items picked for today |
| `+today` `+all` `+sug` `+done` `+dropped` | today's list with finished items · every open item · suggestions only · finished items, newest first · dropped items |

A bare symbol lists its choices: `#` shows the areas with their counts, `^` the projects with their progress, `!` the kinds and `+` the lists. ↩ on one of these rows puts it in the line. Areas with nothing open come after the ones in use: those only finished items have, and tags used only on the clock.

**⇥ extends the line** to the selected row, or to the first row that can be taken. ⌃I does the same. On a choice it completes the last word: `#w` ⇥ becomes `#work`. On an item, or a line logged on the clock, the line becomes its text: `tap` ⇥ becomes `Fix the tap`, and a time at the end stays. When nothing can be taken, the bottom line says so.

**Example:** `#home !idea paint` lists open ideas in `#home` whose text contains "paint". `+done #home` lists what you finished there. `#work !week` lists what is due in `#work` by Sunday.

> Help: `Type to find items`, `#  ^  !  +`, `#area`, `!idea  !project  !task`, `!fri  !week  !+3`, `^project`, `+today  +all  +sug  +done  +dropped`

## 3. Capturing items

When the line is plain words, the list ends with **Capture: …**, with a preview of how the line will be read. ↩ on that row adds the item. ⌘↩ captures the line from any row, so there is no need to go down to it.

| Marker | Means |
|---|---|
| `#area` | tag it with an area (you can use several). An item with no area goes to `#inbox` |
| `!idea` `!project` | the kind. Without a marker it is a task. `!i` `!p` for short |
| `due:2026-12-15` `due:today` `due:tomorrow` `due:+3` | due date |
| `due:fri` `due:friday` `due:week` | due on the coming day of that name, today included; `week` is this week's Sunday |
| `!fri` `!week` `!tomorrow` `!+3` `!2026-12-24` | short for `due:` with the same day. `!today` is the exception: it is the pick for today, not a due date |
| `start:mon` `start:+2` `start:2026-12-24` | the day the work is meant to begin, with the same days as `due:`. Without one an item begins the day it was written down |
| `!today` | put it on today's list |
| `^shed` | put it in the project whose name contains "shed" |

**Example:** `Renew passport #admin due:+14 !today` captures a task in `#admin`, due in two weeks and on today's list. The row reads "Capture: Renew passport · new task in #admin · due … · on today's list".

A line that starts with a time is read as a reminder (chapter 14), so it cannot be captured as an item. A line that ends with a time or a span is meant for the clock (chapter 8), so it has no Capture row; ⌘↩ still captures it, time and all.

> Help: `A line of plain words`, `⌘↩  ⌥↩`

## 4. Acting on one item

↩ on an item opens its menu, in this order:

1. **Start the clock**, or **Stop the clock** if it is running (chapter 8)
2. **Put on / Take off today's list**
3. **Mark done**, or **Reopen** if it is finished
4. **Drop**, or **Restore** on a dropped item. A dropped item shows only under `+dropped`
5. **Its tasks…** (projects only)
   - then **Stats / Board / Timeline / Glance / Time / Next of its tasks** (projects only): the view, filtered to the project. ⌃[ from Its tasks… returns to this menu
6. **Edit…** (chapter 6)
7. **Copy its text**
8. **Everything listed…**, which opens the ⌘⇧↩ menu

A project's menu starts with one more entry, **Add a task…**, above Start the clock: a task is better to clock than the whole project. It opens an empty line: type the task, ↩ adds it inside the project and lists the project's tasks. While the project's own clock runs, Stop the clock stays first; a finished project keeps Reopen first and has Add a task… after Its tasks….

While the menu is open, the right pane shows the item's time today, this week and in all, and its last seven days. For a project it also shows the time on each of its tasks.

**Example:** `passport` ↩, then type `do`, then ↩ marks "Renew passport" done. Typing `do` narrowed the menu to "Mark done".

Four entries have a key of their own, which works on the selected item in the list, in `stats`, in `next` and inside its menu: ⌘D for done or reopen, ⌘T for today's list, ⌘E for Edit…, ⌘K for Drop. On a row that is not an item, such as Capture or a view, the bottom line asks for an item and nothing changes. So `passport` ⌘D does the same as the example above.

> Help: `↩ on an item`, `⌘D  ⌘T  ⌘E  ⌘K`

## 5. Acting on everything listed

⌘⇧↩ opens a menu for every item the search lists. In `stats`, `board` and `timeline` it takes every open item the view shows, and in `next` what waits there. On a line that lists no items, such as `budget` or `undo`, the bottom line says so. It has:

- **bulk actions with counts:** put on or take off today's list, mark done, reopen, drop, and restore for `+dropped`
- **Edit all…** (chapter 6)
- **Copy their text**
- **exports:** PDF overview for the tablet, Markdown export, Org export
- **views of exactly these items:** Stats, Board, Timeline, Glance, Time and Next of these

Exports are grouped by area and saved in `<data folder>/export/`. If **PDF send command** is set, Ariadne runs that command with the PDF's path instead of opening the file.

**Example:** `#home` ⌘⇧↩ → "Put on today's list: 4 items" ↩ picks every open `#home` item for today. `#home` ⌘⇧↩ → "PDF overview for the tablet" writes a printable list.

> Help: `⌘⇧↩`

## 6. Editing items

**Edit…** opens the item in a field of its own, over the panel, in capture syntax. It is an ordinary text field: ← and → move the cursor, ↩ saves and ⎋ cancels, and the panel behind stays as it was. The line under the field says what ↩ will save, or why it cannot be saved yet. Anything you remove from the field is removed from the item.

**Edit all…** takes a change, not a whole item, and applies it to everything listed:

| Type | Change |
|---|---|
| `#area` / `-#area` | add / remove an area |
| `!idea` `!project` `!task` | set the kind. `!i` `!p` `!t` for short |
| `due:+3` `due:fri` `!fri` `!week` `due:2026-12-24` / `due:none` `!none` | set / clear the due date |
| `start:mon` `start:2026-12-24` / `start:none` | set / clear the start day |
| `!today` | put on today's list |
| `^shed` / `^none` | move into / out of a project |

The row says what will change, and on how many items, before you press ↩.

**Example:** to move every idea out of the inbox, type `!idea`, ⌘⇧↩, Edit all…, then `#someday -#inbox`. The row reads "Change 5 items · add #someday · remove #inbox".

> Help: `Edit…`

## 7. Areas and projects

An **area** is a tag that never finishes, and everything is grouped by area. A **project** is an item of its own that can be finished, and tasks and ideas can belong to it. Items point to their project by id, so you can rename a project without losing its tasks.

- **Make one:** `Rebuild shed !project #home`
- **Add to it:** `Buy timber ^shed`. A task with no `#area` takes the project's areas. A `^` that matches no project is refused.
- **See it:** `^shed` lists the project and its open tasks. `^shed +done` lists the finished ones. The project's own menu has **Its tasks…**.
- **Add to it from its menu:** ↩ on the project, ↩ on **Add a task…**, the first entry, type the task, ↩. The list of its tasks (`^shed` alone, or Its tasks…) has the same as a row under the project, **Add a task to …**. Areas, a kind and a due date can be typed as in any new item; with no area the task takes the project's.
- **Move a task:** Edit…, then change the `^` word. For many tasks, use Edit all… with `^shed` or `^none`. On the `board` (chapter 11), drag it onto the project or out of it.

**Example:** after `Rebuild shed !project #home` and `Buy timber ^shed`, the search `!project` shows "Rebuild shed · 0 of 1 done".

> Help: `^project`

## 8. The clock

Time is logged by switching. Starting anything ends whatever was running.

- **On an item:** ↩ ↩, because "Start the clock" is the first menu entry. In `next` (chapter 11) one ↩ is enough. Starting also puts the item on today's list. Marking the running item done or dropping it stops the clock.
- **On anything else:** type it. When the words match no item, the list ends with **Start the clock: coffee**. A free line clocked in the last 7 days is offered as **Resume: coffee**. `#tags` on a free line count as areas. ⌥↩ starts the clock on the line from any row.

**Switching back:** with nothing typed, the list leads with what the clock was on before the current task, noted "the clock was on it from HH:MM". It is offered for 7 days after that clock; a free line that repeats or is kept stays longer.

**Resume rows:** these rows clean themselves, and each has a menu.

- A free line is offered for 7 days after the clock last started on it. Then it leaves the list; its logged time stays.
- A line that repeats stays longer: one clocked in two different weeks of the last 30 days, such as `standup #work`, is offered as long as that holds. The row says "repeats".
- ↩ on a Resume row opens its menu, so ↩ ↩ resumes the line. A time at the end of the typed line still says when: `coffee -20m` ↩ ↩.

| Entry | Does |
|---|---|
| **Start the clock** | resumes the line and closes the panel |
| **Keep it in the list** | the line stays offered however long ago it was clocked. The row says "kept". On a kept line the entry is **Stop keeping it** |
| **Drop it from the list** | removes the line at once, kept or not, until the clock runs on it again. ⌘K on the row does the same without the menu |

A line that has left the list can still be typed: the list then ends with **Start the clock: …**, which logs to the same line. From Alfred's own line, `ari coffee` ↩ on a Resume row still starts at once.

**Example:** on Monday you clock `prod incident 4411 #work` once and `standup #work` as every week. Eight days later `#work` offers "Resume: standup #work" and not the incident.
- **In the past:** put a time or a span at the end of the line, for example `mail 14:30`, `coffee -20m` or `-1h30m lunch`. Such a line is not offered as a new item, so with no matching item ↩ starts the clock. A time that has not happened yet is refused.
- **Stop:** with nothing typed, the running task is the first row, and ↩ stops it. The task before it is the second row, so switching back takes two keys. There is also a stop hotkey.
- **The panel closes** once the clock is started or stopped, whichever row or menu entry did it, and a notification says what happened ("Renew passport from 14:50", "Stopped parser · 0:45"). Everything else leaves it open; ⌘W closes it from anywhere.

**Example:** `coffee #break -20m` ↩ logs a break that started 20 minutes ago. Later, `parser` ↩ ↩ ends the break and starts the clock on the "parser" item.

> Help: `Start the clock`, `Words that are no item`, `mail 14:30 · coffee -20m`, `⌘↩  ⌥↩`

## 9. Unclaimed time

When nothing has run for 15 minutes since a stop today, the list starts with "Unclaimed 0:45 since 10:30". To claim that time:

- **Start the clock since 10:30**, under every start entry or row, logs the whole gap.
- **… since the display came on** starts from the last time the screen woke inside the gap.
- **A split** uses commas to fill the gap in order. Give every part except the last a length; the last part keeps running.
- **What daybook saw**, when the **Daybook program** setting names it, is a row under the unclaimed one: the gap laid out as a split, such as `break 20, Mail 50, Zed parser`. ↩ puts it in the line, where you change the names or lengths and then claim it as any split.

**Example:** after a stop at 12:00, at 13:10 type `lunch 45, hallway chat 15, review pr 212` ↩. This logs lunch 12:00–12:45 and the chat 12:45–13:00, and starts "review pr 212" from 13:00. A split that is longer than the gap is refused.

**Daybook** is a separate program that notes which application, repository or site was in front, and when you were away. Ariadne only asks it (`daybook segments`), and keeps nothing it answers: the journal changes when you claim, as with a split you typed. A part is named by the task daybook has for that stretch, or else by the application and where it was; time away, and time daybook saw nothing in, is a `break`. Stretches under five minutes go to the part before them. A part named exactly as an item runs on that item.

**Reviewing what daybook saw:** `observed` ↩ lists it stretch by stretch, newest first: an application with its repository or site, from when to when, and whether that time is unlogged, partly logged, or on which task. The first word of the line picks the window (`yesterday`, `week`, a date; ⌥↑ ⌥↓ step), and the rest narrows the list.

| Key | Does |
|---|---|
| ↩ on a stretch | asks what to log it on. Type to find a task or a project; ↩ logs the stretch's time on it |
| ↩ on **New task: …** | adds the line as a task, with `#area` and `^project` if typed, and logs the time on it |
| ⌘⇧↩ | asks the same for every stretch listed, so `observed mail` ⌘⇧↩ logs all of today's Mail at once |
| ↩ on **Log … on what is suggested** | after ⌘⇧↩ with nothing typed: every unlogged stretch goes on its own suggestion |

Time already logged inside a stretch moves to the item chosen; time around it stays as it was. `undo` takes back what was logged last, all its stretches at once.

The choice lists every open task and project, the suggested one first; typing narrows it.

A stretch is **suggested** an item in two ways: the item the same application and place was logged on last (*as last time*), or else the item named as the task daybook has for it, confirmed or proposed (*daybook's task*). The suggested item leads the choice, so ↩ ↩ logs on it. What was logged on what is kept in `observed.edn`.

> Help: `lunch 30, chat 25, review`, `observed`

## 10. Editing time: blocks, retagging, undo

**What daybook saw, among the blocks:** with the **Daybook program** setting, `time` also lists the time daybook saw you at something while the clock logged nothing, marked with an eye and cut to what the blocks leave free. ↩ on such a row asks what to log it on, as in `observed` (chapter 9), and leads back to the blocks. Words narrow these rows by the application and place; an `#area` leaves only blocks. ⌘⇧↩ still retags the blocks listed and leaves these rows alone.

**Edit a block:** open `time`, then ↩ on a block. The first rows hold its own `start` and `end`. Type the change; the row says what it will do before you press ↩.

| Type | Does |
|---|---|
| `start 11:30` | move the start. A later start leaves time untracked; an earlier one takes time from the block before |
| `end 13:30` | move the end. An earlier end leaves a gap; a later one moves the next block's start |
| `delete` | the block becomes untracked |
| `inbox zero #work` | rename a free line. An item's block is renamed by editing the item |

An edit that cannot be done shows one row that says why.

With nothing typed, two more rows follow. **Start the clock on it again** resumes what a finished block logged, from now, and closes the panel. On a block logged on an item, **Its item…** opens the item's menu; leaving it or acting in it returns to the blocks.

**Retag many blocks:** in `time` or the glance, ⌘⇧↩, then `#area` adds it to the free lines listed and `-#area` removes it. Blocks logged on items are left alone.

**Undo:** type `undo`, then ↩ takes back the last block edit, claim or retag. Ariadne keeps the last 30.

**Example:** `time yesterday`, ⌘⇧↩, `#work` ↩ tags every free line from yesterday with `#work`. `undo` ↩ takes it back.

> Help: `undo`, `⌘⇧↩ in time`

## 11. Views

Type a view's name and it shows up as a row; ↩ opens it. Inside a view, the line filters what it shows. ⌃[ returns to the list and keeps that filter.

The command words are offered the same way from their first two letters: `bu` offers `budget`, `un` `undo`, `nu` `nudges`, `ba` `bar` and `de` `demo`, and ↩ or ⇥ on the offer completes the word.

The filter can follow the name in the same line: `time yesterday`, `glance week #work` or `board #w` lead the list with a row such as **Time: yesterday**, and ↩ opens the view already filtered. This works from Alfred's own line too: `ari glance week` ↩ opens the panel on that row. `help word` is the exception, since it explains the word in the list. `next` takes no filter this way either: a line that begins with "next" and goes on, such as `next steps for the parser`, is more often a new item, so the filter is typed inside the view.

A new item or a free line whose first word is a view's name, such as `board meeting notes`, therefore has the view as its first row. Capture and Start are still the last rows, and ⌘↩ or ⌥↩ reach them directly.

| View | Shows |
|---|---|
| `help` or `?` | keys, filters and views as rows; typing narrows them, and ↩ on a row opens its article |
| `stats` | the list stays, and the pane shows bars: open items by area, kind and due date, done per week, the oldest open items, and time today and this week. An item's menu, its edit and ⌘D ⌘T ⌘E ⌘K return here, not to the list |
| `board` | one column per area with its open items; today's picks and overdue items are marked. Its cards are dragged with the mouse to restructure the items |
| `timeline` | opens the timeline in a window of its own and closes the panel: time across, areas down, from an hour to a year, with a bar per item from its start day to its due day, shaded where the clock was on it (see below) |
| `glance` | where the time went, drawn (chapter 12) |
| `time` | the clock's blocks with totals (chapter 12) |
| `observed` | what daybook saw, stretch by stretch, to log on tasks and projects (chapter 9) |
| `next` | what waits to be taken up: the suggestions with their reasons, and keys that act at once |

**Board:** this view is for seeing everything open at once and putting it in shape, with the mouse. Every item is a card. A project is a card that holds its tasks of the same area; a task whose project is in another column is drawn on its own. Pick a card up and a blue line shows where it would land. Every drop is saved at once, and the bottom line says what it did.

| Drop a card | And |
|---|---|
| in another column | it changes area: the area it came from is swapped for the new one, and its other areas stay. A project takes along the tasks drawn inside it |
| on a project | it becomes one of the project's tasks, at the place of the blue line |
| out of its project, anywhere else in a column | it leaves the project |
| higher or lower | it keeps that place. A column ordered once stays in your order, and what is added later comes after it |
| on **task**, **idea** or **project** above the columns | it becomes that kind. A task or an idea made a project leaves the project it was in |

Double-click a card to edit it: the item opens in the field of Edit… (chapter 6), over the board. ↩ saves and draws the board again with its filter; ⎋ cancels and leaves the board as it was.

The order is the board's own: the list and the other views sort as before. The line filters the board while you drag, so `board #home` is the place to order one area and `board !idea` the place to sort the ideas out. `undo` does not take a drop back; drag the card back instead.

**Next:** this view is for pulling the next thing to work on. It lists the suggestions of chapter 2 in their order: carried over, then due, then the oldest of each area. The keys act without a menu:

| Key | In `next` |
|---|---|
| ↩ or → | start the clock on the selected item, put it on today's list and close the panel |
| ⌘T | put it on today's list without starting |
| ⌘D | mark it done |
| ⌘K | drop it |
| ⌘E | edit it |
| ⌘↩ | open its menu, for anything else, such as starting the clock since a gap. ⌃[ there returns to `next` |
| ⌘⇧↩ | the menu for everything that waits |

After ⌘T, ⌘D, ⌘K and an edit the view stays open with what still waits, so an item carried over from an earlier day is decided in one key: taken up again, finished or dropped. Words, `#area`, `!kind` and `^project` in the line narrow the list. The fourth hotkey opens the panel in this view (chapter 16).

**Help articles:** every help row that is not a view has an article: the row's line, a few paragraphs and examples to type. ↩ on the row opens it, from the help and from a `? word` row in the list. The line stays as it was, so ⌃[ returns to the same rows, and typing over an article searches again where it was opened.

**Asking a chat model:** if you run a local model (llama.cpp's `llama-server`, or any server with an OpenAI-compatible `/v1/chat/completions` that honours a JSON schema), set **Chat model server** to its address. A question after `?` that no help row holds word for word, such as `? how do I move a task to another day`, is then put to the model, and so is one typed in the help. The list leads with **Asking the chat model…**, and a moment after you stop typing it shows up to three help rows, the best first; ↩ on one opens its article.

- The model can only name rows that exist, so it cannot invent a key or a command.
- It is sent the question and the help's rows with their examples. Your items, areas and time never leave the helper.
- Only `?` asks. `help word` and plain words are matched as before, so a task that begins with "help" is never sent.
- An answer is kept until the help changes. A server that fails shows **The chat model did not answer** with the reason, and is tried again after a minute and a half.
- **Chat model** names the model when the server serves several; leave it empty for a server with one. The rows and examples come to about 4,000 tokens, so a context of 8k is enough.

**Example:** `board` ↩, then `#w` shows only the areas that start with w. Dragging "Fix the tap" from `#home` onto "Rebuild shed" makes it a task of the shed. `board #w` ↩ gets there in one line. `? retag` ↩ opens the article on retagging blocks. `next` ↩ ↩ starts the clock on the first item that waits; `next` ↩ ⌘K drops it instead.

> Help: `stats, board, timeline, glance, time, help or ?`, `Drag on the board`, `next`

## 12. The glance and the time view

In both views, the first word of the line picks the window and the rest filters:

| Word | Window |
|---|---|
| `today` `yesterday` `-3` `2026-11-27` | a day |
| `week` `lastweek` `2026-W47` | a week, Monday to Sunday |
| `month` `lastmonth` `2026-10` | a month |

The pages:

- **The glance:** a day is a timeline to the minute with bars by area, project and task. A week has one lane per day. A month is a calendar shaded by hours. Each area keeps the same colour on every page.
- **The time view:** the blocks, newest first, with totals in the pane.

**The timeline** (`timeline`) is a program of its own, `ariadne-timeline`, that reads the same folder. ↩ on its row starts it and closes the panel; what follows the word is passed on, so `timeline week #home` opens on this week with `#home` in its filter. The window can be moved, resized and left open: it reads the files again when they change. It draws every item its filter keeps as a bar, in the row of each of its areas:

- **A bar** runs from the item's start day to its due day, or to the day it was done. Its tick is the due date, and the red part after it is how long it has been overdue. A done item is struck through.
- **The stronger shade inside a bar** is tracked time: the exact stretch the clock was on the item, or, from the week scale outwards, the days it was worked on.
- **The strip along the top of a row** holds clock time with no bar to sit on, such as `lunch #break`. From the week scale outwards it is one bar per day with the area's total.
- **Reminders** have a row of their own.
- **Observed**, a strip under the dates, shows what daybook saw, when the **Daybook program** setting names it and single blocks are drawn (about a week on screen or less). It is there to set against the clock's blocks; point at a stretch for its window and times.
- **Only what touches the time on screen is drawn.** A row with nothing in view is gone. With less than a day on screen, only items the clock was on in that stretch keep their bars.
- **Moving around:** drag the background or scroll to move through time, pinch or ⌘-scroll to zoom from years down to minutes, and use Hour, Day, Week, Month, Year and ‹ Today › in the toolbar.
- **Changing area:** drag an open item's bar up or down into another row. The row lights up and a label names both areas; on release the area it was dragged from is swapped for the new one and its other areas stay, as on the board. A project takes along its tasks in the row it leaves. Only rows on screen can be dropped on.
- **Changing days:** drag a bar's right end to set its due day, its left end to set its start day, or the bar along its row to move both. A label follows the pointer with the new days, and nothing is saved until the button is released; the line under the toolbar then says what was moved. `undo` does not take a drag back.
- **Filter:** the field in the toolbar takes what the panel's line takes: words, `#area`, `^project`, `!idea`. Click a bar for its details.
- **Switches:** Done hides finished items. Open items with no due date and no time logged are hidden until "Undated, not started" is ticked.

**Work and other:** every glance page has a bar under the total that sets the time in your work areas against everything else, with both times and their shares. The board and the timeline lead with the same bar for today and for this week. What counts as work is the **Work areas** setting, `#work` and `#w` by default; a block counts when any of its areas is one of them. In the glance the bar follows the filter; on the board and the timeline it counts all the time logged.

↩ in the glance lists the same blocks in `time` so you can edit them, and ⌘⇧↩ retags them. ⌃[ from those blocks, or from a block's edit, leads back to the glance. ⌥↑ and ⌥↓ step back and forward, but never past today.

**Example:** `glance` ↩, then `week #work` shows this week's `#work` time. ⌥↑ moves to `lastweek`.

> Help: `⌥↑  ⌥↓  or  ⌃,  ⌃.`, `work and other`, and the Glance and Time rows

## 13. Budgets

A budget is time you mean to give something every day, week or month. Write the length last. Without a period the budget is weekly. A new budget with the same period and target replaces the old one, and a length of `0` removes it.

```
budget week #lexer 10h        an area (matched by prefix)
budget day ^shed 45m          a project and its tasks
budget month deep work 20h    blocks whose text holds every word
budget week #lexer 0          remove the budget
```

`budget` alone lists every budget with the time logged so far; ↩ on one opens its menu: **Change its length…** puts its line back for a new length, and **Remove it** removes it. The glance shows budgets as meters above the timeline. Time is counted when it is shown, so a budget added on Friday already counts Monday's work.

**Example:** `budget #lexer 8h` ↩. The row then reads "h:mm of 8:00 this week · N%".

> Help: `budget week #lexer 10h`

## 14. Reminders

A time as the **first** word sets a reminder. When it is due, the text fills the screen in Large Type and a notification stays behind.

```
+15m tea                          in 15 min; +30s, +1h30m and a bare +15 (minutes) work too
21:00 stand up                    today, or tomorrow if 21:00 has passed; 9pm works too
daily 9:00 standup                also weekdays, weekends, mon,thu
every 45m drink water until 18:00 until a time, a day (fri) or a date
```

`rem` or `reminders` lists everything waiting, next first; words after it narrow the list. ↩ on a reminder opens a menu: Edit…, Cancel it / Skip the next one / Stop it, Stop all N with this text, and Show it now. A repeat whose next firing is skipped offers **Do not skip the next one**. ⌘⇧↩ stops everything listed.

A time at the **end** of a line still sets a past start for the clock, so `standup 9:30` is not a reminder.

**Example:** `rem water` ⌘⇧↩ ↩ stops every "water" reminder.

> Help: `+15m tea · 21:00 stand up`, `daily 9:00 standup · every 45m water`, `reminders or rem`

## 15. Nudges and the menu bar

**Nudges:** `nudges` ↩ turns them on, and ↩ again turns them off. By default you get a notification every 15 minutes, 09:00–19:00 on weekdays, saying what the clock thinks you are doing, for example "Still on parser · 0:42?". You don't need to answer: ignoring a nudge means it is right. When nothing is running, the nudge also names up to three things to take up, today's picks first and then what `next` lists: "Nothing running since 09:30. Next: Fix the tap · Water the fern. Ignore if you're away." While nudges are on, the `nudges` row says whether one would come now, and why not if it wouldn't.

**Menu bar:** with [SwiftBar](https://swiftbar.app) installed, `bar` ↩ installs the plugin. It shows the running task and its time, or unclaimed time that turns grey, yellow, orange and then red over the **Unclaimed ladder**. Its menu stops the clock, resumes recent tasks and lists reminders. Of the free lines it resumes only those the list offers as Resume rows (chapter 8). Run `bar` again after you change the settings.

Notifications come from Alfred, so only Alfred needs permission under System Settings › Notifications.

**Example:** `nudges` ↩ shows "Nudges on: every 15 min, 09:00–19:00 weekdays".

> Help: `nudges`, `bar`

## 16. Without the panel

**From Alfred's main line:** `ari <text>` shows the panel's rows for that text as Alfred results, and ↩ acts at once, with a notification as the answer:

| Row | ↩ |
|---|---|
| Capture, Start the clock, claims, Remind, Budget, Stop, undo, demo | does it |
| an existing open item | starts the clock on it, from the time in the line if there is one |
| a finished item, or an item with a time that has not happened yet | opens the panel with the line |
| a `#`, `^` or budget choice | completes the line |
| a view, a reminder, Open Ariadne | opens the panel there |

⌘↩ on any row opens the panel with the line as typed.

**Hotkeys:** you get four, and each needs a key the first time:

- open the panel
- open it inside **Second hotkey's filter** (default `#w`): the line stays empty and the filter is shown at its right end, so typing cannot overwrite it. What you type is read as if the filter followed it, so the list is narrowed, new items land in that area and free lines carry the tag; a time at the end still counts. Reminders, budgets, views, `undo` and help are left as typed
- open it in `next`, the view of what waits to be taken up (chapter 11)
- stop the clock

**Terminal:** `cd rust && cargo install --path .` installs the helper as `ariadne`:

```sh
ariadne add "Call the bank #admin !today"
ariadne list "#home"
ariadne export org "#home #work"            # md, org or pdf
ariadne clock start mail "#work" 14:30
ariadne clock                                 # what runs, today's total
ariadne clock stop
ariadne remind +15m tea
ariadne budget week "#lexer" 10h
ariadne undo
ariadne demo on                               # made-up data to try things on; demo off returns
ariadne import-tally ~/path/to/tally.db       # safe to run again
```

`ariadne` with no arguments prints the full usage. In a terminal, the helper reads its settings from environment variables (chapter 17).

**Example:** `ari passport -10m` ↩ starts the clock on "Renew passport" from ten minutes ago, without opening the panel.

## 17. Configuration

These settings are in Alfred › Workflows › Ariadne › Configure. In a terminal, the helper reads them as environment variables with the same names.

| Setting | Variable | Default |
|---|---|---|
| Data folder | `ariadne_dir` | `~/ariadne` |
| Day starts at | `day_starts` | `00:00`. With `04:00`, 1 a.m. belongs to the evening before |
| Tag aliases | `tag_aliases` | none. `w=work, l=lexer` spells `#w` out as `#work` |
| Work areas | `work_areas` | `#work` and `#w`. The areas that count as work in the work split (chapter 12); aliases apply |
| Nudge every / between / on weekends | `nudge_every`, `nudge_hours`, `nudge_weekends` | `15`, `09:00-19:00`, `no` |
| Unclaimed ladder / sounds | `unclaimed_ladder`, `unclaimed_sounds` | `15,30,45,60`, `yes` |
| SwiftBar plugin folder | `swiftbar_plugins` | SwiftBar's own |
| Keyword | `keyword` | `ari` |
| Second hotkey's filter | `hotkey_filter` | `#w` |
| PDF page size / font / send command | `pdf_page`, `pdf_font`, `pdf_command` | `a5`, Georgia, none |
| Daybook program | `daybook_program` | none: nothing is asked. `~/.cargo/bin/daybook` offers what daybook saw in unclaimed time (chapter 9) and draws it in the timeline (chapter 12) |
| Chat model server / model / API key | `chat_url`, `chat_model`, `chat_key` | none: no model is asked. `http://127.0.0.1:8080` asks a llama-server on this Mac (chapter 11) |
| Key: capture the line / start the clock on the line / everything listed | `key_capture`, `key_start`, `key_all` | `⌘↩`, `⌥↩`, `⌘⇧↩` |
| Key: done / today / edit / drop | `key_done`, `key_today`, `key_edit`, `key_drop` | `⌘D`, `⌘T`, `⌘E`, `⌘K` |
| Key: back / close | `key_back`, `key_close` | `⌘.`, `⌘W` |

After you change the nudge settings, turn nudges off and on again. After you change the ladder or sounds, run `bar` again.

**Keys:** write a key as its modifiers and then the key itself, in glyphs: `⌃⌥D` is Control, Option and D. The description under each field has the glyphs to copy. Reopen the panel after a change; the hints and the help then name the new key. The arrows, ↩, ⇥, ⎋, ⌃[ and the keys that step through days are fixed.

**Example:** with a window manager that takes ⌘D, set **Key: done** to `⌃⌥D`. The pane then reads "⌃⌥D done", and `passport` ⌃⌥D marks the item done.

## 18. Your data

Everything is in the data folder, with one record per line. You can edit any of these files by hand.

| File | Holds |
|---|---|
| `items.edn` | items |
| `journal.edn` | clock transitions: to an item (`:item`), to a free line (`:line`) or to nothing (`:stop`) |
| `budgets.edn` | budgets |
| `resume.edn` | the free lines you keep among the Resume rows (`:kept`) and those you dropped (`:dropped`, with the moment) |
| `reminders.edn` | reminders waiting. Each one also has a launchd agent |
| `undo.edn` | the last 30 time edits |
| `observed.edn` | which item each thing daybook saw was last logged on (`:seen`, `:item`), to suggest it again |
| `export/` | PDF, Markdown and Org exports |

```clojure
{:id "mx2889yj" :kind :task :status :open :text "Renew passport" :areas #{:admin} :created "2026-11-20" :due "2026-12-01" :today "2026-11-30" :project "mx2889ym"}
```

| Key | Values |
|---|---|
| `:kind` | `:task` `:idea` `:project` |
| `:status` | `:open` `:done` `:dropped` |
| `:areas` | a set of keywords; an item with none is in `:inbox` |
| `:created` `:due` `:done` | `"YYYY-MM-DD"` |
| `:today` | the day the item was picked for |
| `:project` | the id of the project the item belongs to |
| `:rank` | the item's place among its neighbours on the board, a whole number; only items placed by hand have one |

Keys that Ariadne doesn't know, such as `:note` or `:url`, are kept as they are.

**Example:** add `:note "ask about the express fee"` to an item. It survives every later action. If `items.edn` doesn't parse, the panel names the file and writes nothing.

## 19. The demo

`demo` ↩ switches to made-up data that shows every feature, so anything in this manual can be tried without touching your own. Your files wait as they are; `demo` ↩ again returns to them.

The demo holds:

- **Items:** some forty, in `#home`, `#work`, `#lexer`, `#admin`, `#someday` and the inbox: tasks, ideas and two projects with tasks done and open, picks for today, one carried over from yesterday, due and overdue items, finished items in each of the last five weeks, and dropped ones.
- **Time:** five weeks of days on items and free lines, with gaps left untracked. The clock runs on "Fix the parser error messages", and "mail #work" before it waits to be switched back to.
- **Around the clock:** a budget a day, a week and a month; four reminders, one of them with its next firing skipped; Resume lines that repeat, two that are kept and one that was dropped; one block edit for `undo` to take back.

The examples of this manual find what they name there: `passport`, `#home !idea paint`, `^shed`, `budget`, `rem water`, `glance week #work`.

While the demo is on, everything reads and writes it: the panel, Alfred's line, the menu bar, nudges and the terminal. The bottom right says "Demo data", and with nothing typed the list ends with the row `demo`, which puts the word in the line.

| Inside the demo | Does |
|---|---|
| `demo` ↩ | **Leave the demo:** your own data is back. The demo goes, with whatever you changed in it |
| `demo` ↓ ↩ | **Make the demo anew:** fresh made-up data, counted from now. Use it for a demo left on overnight, whose clock is still running and whose picks are yesterday's |

- **Reminders:** the demo's are only listed and never fire. Your own keep firing while the demo is on, and are the one part of your data that changes meanwhile: a reminder that fires once is gone when you return.
- **Where it is:** a folder named `demo` inside the data folder, with the same files as your own (chapter 18) and a `demo.edn` that says when it was made. A folder of yours with that name is never touched: the switch is refused until you move it.
- **Terminal:** `ariadne demo` says which data is in use; `ariadne demo on`, `off` and `anew` switch.

**Example:** `demo` ↩, then `glance month` ↩ draws five weeks of made-up days. `demo` ↩ brings your own list back.

> Help: `demo`
