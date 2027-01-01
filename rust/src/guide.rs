pub struct View {
    pub name: &'static str,
    pub glyph: &'static str,
    pub title: &'static str,
    pub note: &'static str,
}

pub const VIEWS: [View; 8] = [
    View { name: "help", glyph: "questionmark.circle", title: "Help", note: "the keys, the filters and the views, as rows" },
    View { name: "stats", glyph: "chart.bar", title: "Stats", note: "bars in the side pane: by area, kind and due date, done per week, oldest open" },
    View { name: "board", glyph: "rectangle.split.3x1", title: "Board", note: "areas side by side, each with its open items · drag a card to another area, into a project, up or down, or onto a kind · double-click it to edit" },
    View { name: "timeline", glyph: "calendar", title: "Timeline", note: "opens a window of its own: time across, areas down, a bar per item from its start to its due day, shaded where the clock was on it · drag a bar to another row or by its ends" },
    View { name: "glance", glyph: "chart.bar.xaxis", title: "Glance", note: "the day at a glance: total, a timeline to the minute, bars by area, project and task · week: a lane per day · month: a calendar · ↩ lists its blocks to edit · ⌥↑ ⌥↓ step back and forward" },
    View { name: "time", glyph: "clock", title: "Time", note: "the blocks of today, with totals · inside: yesterday, week, lastweek, month, lastmonth or a date · ↩ on a block edits it" },
    View { name: "observed", glyph: "eye", title: "Observed", note: "what daybook saw today, stretch by stretch, with where its time is logged · inside: yesterday, week or a date, then words · ↩ logs a stretch on a task or a project · {all} logs every stretch listed" },
    View { name: "next", glyph: "arrow.right.circle", title: "Next", note: "what waits to be taken up: carried over, then due, then the oldest of each area · ↩ starts the clock at once · {today} today · {done} done · {drop} drop" },
];

pub struct Topic {
    pub title: &'static str,
    pub note: &'static str,
    pub article: &'static [&'static str],
    pub examples: &'static [(&'static str, &'static str)],
}

// in an article and in what an example does, `backticks` mark what is typed
pub const TOPICS: [Topic; 36] = [
    Topic {
        title: "Type to find items",
        note: "every word must appear in the text · with nothing typed: today's picks, then a row that counts what waits in next",
        article: &[
            "The line only searches: nothing changes until you press ↩. Every word you type must appear in an item's text, in any order, and each keystroke narrows the list.",
            "With nothing typed, the list is today's open picks. Under them one row, such as Next: 4 waiting, counts the suggestions and names the first; ↩ on it opens `next`, where they are listed with their reasons.",
            "Words combine with `#area`, `!idea`, `^project`, a day such as `!fri` and the `+` lists. The bottom right always says how many were found and in which list.",
        ],
        examples: &[
            ("passport", "open items with “passport” in their text"),
            ("#home !idea paint", "open ideas in #home whose text holds “paint”"),
            ("+done #home", "what you finished in #home, newest first"),
            ("zzz +all", "“Nothing here”, as long as no open item holds zzz"),
        ],
    },
    Topic {
        title: "#  ^  !  +",
        note: "type the bare symbol to see every area, project, kind or list as rows, with what they hold under them; ↩ on a row puts it in the line, ⇥ or ⌃I extends what you typed to the first one, or to the first item found",
        article: &[
            "A symbol with nothing after it asks what there is to choose from. The choices come first as rows, and the items they hold follow.",
            "`#` lists the areas with their counts, `^` the projects with their progress, `!` the three kinds and `+` the five lists. Letters after the symbol narrow the choices. ↩ on a choice completes it in the line, so you never have to remember how an area or a project is spelled.",
            "⇥ does the same without leaving the line, and ⌃I is the same key: it extends the line to the selected row, or to the first row that can be taken. On a choice that completes the last word, so `#w` ⇥ becomes `#work`. On an item, or a line logged on the clock, the line becomes its text, with a time at the end kept.",
            "Areas with nothing open are offered too, after the ones in use: areas that only finished items have, and tags used only on the clock.",
            "This works on the last word of the line in the list, so it also completes a new item. In Edit… and Edit all… the words are typed out in full.",
        ],
        examples: &[
            ("#", "every area as “N open · N today”, then every open item"),
            ("#w", "only the areas that start with w, then their items"),
            ("#w ⇥", "the line becomes the first of those areas, say `#work`"),
            ("tap ⇥", "the line becomes the first item found, say `Fix the tap`"),
            ("^", "every project with “N of M done”, then the items inside projects"),
            ("Buy stamps #", "the areas, to pick where the new item goes"),
        ],
    },
    Topic {
        title: "#area",
        note: "every area starting with that: #w is #work and #week · several mean any of them",
        article: &[
            "An area is a tag that never finishes, and everything is grouped by area: the overview, the board, the exports and the time totals. An item with no area is in `#inbox`.",
            "In a search, `#` matches by prefix, and several areas mean any of them. On a new item the area is saved as written, unless the Tag aliases setting spells it out: with `w=work`, `#w` is saved as `#work`.",
            "Free lines on the clock carry areas the same way, so their time is counted with the area's items.",
        ],
        examples: &[
            ("#home", "open items in #home"),
            ("#w", "items of every area starting with w, such as #work and #week"),
            ("#home #work", "items in either area"),
            ("Call the plumber #home #urgent", "a new task in both areas"),
        ],
    },
    Topic {
        title: "!idea  !project  !task",
        note: "only that kind · short: !i !p !t",
        article: &[
            "Every item is a task, an idea or a project. A task is something to do, and it is the kind an item gets without a marker. An idea is kept without asking to be done: it is never suggested for today. A project can be finished like a task, and tasks and ideas can belong to it.",
            "In a search the marker keeps only that kind. On a new item it sets the kind, and in Edit… or Edit all… it changes it.",
            "Each marker has a short form, its first letter: `!i`, `!p` and `!t`. It does the same everywhere the long one does. `!today` is still the today marker, not a task.",
        ],
        examples: &[
            ("!idea", "every open idea"),
            ("!project", "the projects with their progress, such as “Rebuild shed · 0 of 1 done”"),
            ("Paint the fence green !idea #home", "captures an idea in #home"),
            ("!idea {all} Edit all… !task", "turns every idea listed into a task"),
            ("!i", "every open idea, the short way"),
            ("Rebuild shed !p #home", "captures a project in #home"),
        ],
    },
    Topic {
        title: "^project",
        note: "on a new item or in Edit…: puts the task in that project, by any part of its name: ^shed · in the search: that project and its tasks",
        article: &[
            "A project is an item of its own, made with `!project`. Other items point to it, so a project can be renamed without losing its tasks.",
            "`^` and any part of the name puts a new item into the project. A task with no `#area` takes the project's areas. A `^` that matches no project is refused, so a typing mistake cannot start a second project.",
            "In a search, `^shed` lists the project and its open tasks, and a row under the project offers Add a task to it…. The project's own menu starts with Add a task…, which opens an empty line for a new task inside the project, since a task is better to clock than the whole project; Its tasks… is there too. To move a task, change the `^` word in Edit…; for many at once use Edit all… with `^shed` or `^none`.",
        ],
        examples: &[
            ("Rebuild shed !project #home", "makes the project"),
            ("Buy timber ^shed", "a new task in it, in #home without typing the area"),
            ("^shed", "the project and its open tasks"),
            ("^shed +done", "the tasks already finished"),
            ("#home {all} Edit all… ^none", "takes every #home item listed out of its project"),
        ],
    },
    Topic {
        title: "+today  +all  +sug  +done  +dropped",
        note: "today's list with finished ones · every open item · suggestions only · finished, newest first · dropped, to restore",
        article: &[
            "The five lists. `+today` is everything picked for today, finished ones included, so it shows what the day was meant to hold and how far it got. `+all` is every open item, `+sug` only the suggestions, `+done` what is finished, newest first.",
            "`+dropped` is what was dropped. A dropped item shows in no other list. Its menu starts with Restore, which opens it again, and {all} restores everything listed.",
            "A pick belongs to the day it was made. An item picked yesterday and not finished is not on today's `+today`: it leads the suggestions as “carried over from …” until you put it on the list again with {today}, `!today` or by starting its clock, or until you finish or drop it.",
            "The suggestions are not in the list with nothing typed. `+sug` lists them like any search, with ↩ for the menu; `next` is the same list with keys that act at once.",
            "A list combines with words, areas and kinds.",
        ],
        examples: &[
            ("+today", "today's picks, the finished ones ticked"),
            ("+sug", "carried over, then due, then the oldest of each uncovered area"),
            ("+done #work", "what was finished in #work"),
            ("+all tax", "every open item about tax, whether picked or not"),
            ("+dropped ↩ ↩", "restores the first dropped item listed"),
        ],
    },
    Topic {
        title: "A line of plain words",
        note: "its last row captures it as a new item: text #area !idea !fri !+3 due:2026-12-24 !today",
        article: &[
            "When the line is plain words, the list ends with Capture: …, which previews how the line will be read. ↩ on that row adds the item; {capture} captures from any row, so there is no need to go down to it.",
            "Markers can stand anywhere in the line. `#area` tags it, and several are allowed; with none the item goes to `#inbox`. `!idea` or `!project` sets the kind; without one it is a task. `due:` takes a date, `today`, `tomorrow`, `+3` for a number of days, a day of the week such as `fri`, or `week` for this week's Sunday. A day's name means the coming one, today included. `!` is short for `due:`, so `!fri` is `due:fri`; only `!today` is something else. `!today` puts it on today's list. `start:` takes the same days and says when the work is meant to begin; without one an item begins the day it was written down. `^shed` puts it in the project whose name contains “shed”.",
            "A line that starts with a time is a reminder, and one that ends with a time or a span is meant for the clock, so neither has a Capture row. {capture} still captures the second kind, time and all.",
        ],
        examples: &[
            ("Renew passport #admin due:+14 !today", "a task in #admin, due in two weeks, on today's list"),
            ("Call the bank due:tomorrow", "a task in #inbox, due tomorrow"),
            ("Send the report #work !fri", "due on the coming Friday; `due:fri` is the long form"),
            ("Tidy the shed #home due:week", "due by the end of this week, its Sunday"),
            ("Paint the fence green !idea #home", "an idea in #home"),
            ("Buy timber ^shed", "a task in the project Rebuild shed"),
        ],
    },
    Topic {
        title: "↩ on an item",
        note: "a menu of what can be done with it: start the clock, today, done, drop, edit, copy",
        article: &[
            "↩ on an item opens its menu: Add a task… first for a project, Start the clock (or Stop the clock while it runs), Put on or Take off today's list, Mark done (or Reopen), Drop, Its tasks… for a project, Edit…, Copy its text, and Everything listed…. A dropped item, found with `+dropped`, offers Restore.",
            "The first entry is the usual choice, so ↩ ↩ starts the clock. Typing in the menu narrows its entries, and ⌃[ goes back to the list with the line as it was.",
            "While the menu is open, the pane on the right shows the item's time today, this week and in all, and its last seven days. For a project it adds the time on each of its tasks.",
        ],
        examples: &[
            ("passport ↩ ↩", "starts the clock on “Renew passport”"),
            ("passport ↩ do ↩", "marks it done: typing `do` narrows the menu to Mark done"),
            ("+done passport ↩ ↩", "reopens it, as Reopen is the first entry of a finished item"),
        ],
    },
    Topic {
        title: "{done}  {today}  {edit}  {drop}",
        note: "on an item, in the list or in its menu, without going through the menu: done or reopen · on or off today's list · edit · drop",
        article: &[
            "Four menu entries have a key of their own. {done} marks the selected item done, or reopens a finished one. {today} puts it on today's list or takes it off. {edit} opens it in Edit…. {drop} drops it; a dropped item is restored from its menu under `+dropped`.",
            "The keys work on the selected item in the list, in stats, in `next` and inside its menu, and the line stays as it was, so several items can be handled one after another.",
            "On a row that is not an item, such as Capture or a view, the bottom line asks for an item and nothing changes.",
        ],
        examples: &[
            ("passport {done}", "“Done: Renew passport”"),
            ("+done passport {done}", "“Reopened: Renew passport”"),
            ("#home {today}", "puts the first #home item on today's list, and {today} again takes it off"),
            ("passport {drop}", "“Dropped: Renew passport · +dropped lists it”"),
        ],
    },
    Topic {
        title: "next",
        note: "what waits to be taken up, with keys that act at once: ↩ starts the clock · {today} today · {done} done · {drop} drop · the fourth hotkey opens the panel here",
        article: &[
            "`next` is for pulling the next thing to work on. It lists the suggestions, each with its reason: first the items picked on an earlier day and not finished, then the items overdue or due within 3 days, then the oldest open item of every area that has nothing on today's list. Ideas are never listed.",
            "Here ↩ does not open a menu: it starts the clock on the selected item, puts it on today's list and closes the panel. {today} puts it on today's list without starting, {done} marks it done, {drop} drops it and {edit} edits it. After each of these the view stays open with what still waits, so a carried-over item is decided in one key: taken up again, finished or dropped.",
            "{capture} opens the item's menu for everything else, such as Start the clock since a gap, and ⌃[ there leads back here. {all} acts on everything listed. Words, `#area`, `!kind` and `^project` in the line narrow the list.",
            "The fourth hotkey opens the panel in this view. Without it, type `next` and press ↩, or press ↩ on the row Next: N waiting that ends the list when nothing is typed. A filter is typed inside the view, since a line that begins with “next” and goes on is taken as a new item.",
        ],
        examples: &[
            ("next ↩ ↩", "starts the clock on the first item that waits, and the panel closes"),
            ("next ↩ {drop}", "drops the first one, and the list moves up"),
            ("next ↩ #work", "only what waits in the areas that start with work"),
            ("next ↩ {capture}", "the menu of the first one; ⌃[ returns to next"),
        ],
    },
    Topic {
        title: "{all}",
        note: "the same menu for everything listed, plus exports and the stats, board, timeline, glance and time of just those",
        article: &[
            "{all} opens a menu for every item the search lists, inside the second hotkey's filter when the panel was opened with it. In stats, the board and the timeline it takes every open item the view shows, and in `next` what waits there. Its bulk actions carry counts: put on or take off today's list, mark done, reopen, drop. Then come Edit all…, Copy their text, the exports, and the views of exactly these items.",
            "The exports are a PDF overview for the tablet, Markdown and Org, grouped by area and saved in the export folder inside the data folder. With a PDF send command set, the PDF is handed to that command and not opened.",
            "Search first, then act: the menu's heading says what is listed, and each row says how many items it would change before you press ↩.",
        ],
        examples: &[
            ("#home {all} ↩", "“Put on today's list: 4 items” picks every open #home item"),
            ("#home {all} pdf ↩", "writes a printable list of #home"),
            ("^shed {all} board ↩", "the board of just that project's items"),
            ("+done #work {all} copy ↩", "copies what was finished in #work, one line each"),
        ],
    },
    Topic {
        title: "Edit…",
        note: "the item opens in a field of its own as text #areas due:… · there ← → move the cursor, ↩ saves, ⎋ cancels · for a list: #area adds, -#area removes, !kind, due:+3, due:none",
        article: &[
            "Edit… opens the item in a field of its own, over the panel, written in capture syntax. It is an ordinary text field: ← and → move the cursor, ↩ saves and ⎋ cancels, and the panel behind stays as it was. Under the field a line says what ↩ will save, or why it cannot be saved yet. The field is the whole item: an area or a due date removed from it is removed from the item.",
            "Edit all…, in the {all} menu, takes a change and applies it to everything listed. `#area` adds an area and `-#area` removes one, `!idea` `!project` `!task` set the kind, `due:+3` or a date sets the due date and `due:none` clears it, `start:mon` sets the start day and `start:none` clears it, `!today` puts the items on today's list, `^shed` moves them into a project and `^none` out of one.",
            "The row says what will change, and on how many items, before you press ↩. Words that mean nothing here are named as ignored.",
        ],
        examples: &[
            ("passport {edit}", "a field opens with `Renew passport #admin due:2026-12-15`, ready to change"),
            ("!idea {all} Edit all… #someday -#inbox", "“Change 5 items · add #someday · remove #inbox”"),
            ("#home {all} Edit all… due:none", "clears the due date of every #home item listed"),
        ],
    },
    Topic {
        title: "Start the clock",
        note: "first in an item's menu, so ↩ ↩ starts it and ends whatever was running · it also goes on today's list",
        article: &[
            "Time is logged by switching: starting anything ends whatever was running, so there is never a clock to stop first.",
            "On an item, Start the clock is the first menu entry, so ↩ ↩ starts it. Starting also puts the item on today's list. Marking the running item done, or dropping it, stops the clock.",
            "With nothing typed, the running task is the first row and ↩ stops it. The task before it is the second row, so switching back takes two keys. The panel closes once the clock is started or stopped, and a notification says what happened.",
        ],
        examples: &[
            ("parser ↩ ↩", "ends what was running and starts “parser”: “parser from 14:50”"),
            ("↩", "with nothing typed, stops the running task: “Stopped parser · 0:45”"),
            ("parser -10m ↩ ↩", "starts “parser” from ten minutes ago"),
        ],
    },
    Topic {
        title: "Words that are no item",
        note: "the last rows start the clock on them as a free line, or resume one logged before · #tags count as areas",
        article: &[
            "Not everything worth timing is worth an item. When the words match nothing, the list ends with Start the clock: …, and ↩ logs them as a free line. {start} starts the clock on the line from any row.",
            "A free line clocked in the last 7 days is offered as Resume: …, so the same words add up to one total. `#tags` on a free line count as areas, and its time is counted with that area.",
            "A free line can be renamed or retagged later in the time view.",
        ],
        examples: &[
            ("coffee #break", "“Start the clock: coffee”, counted in #break"),
            ("coffee", "“Resume: coffee #break”, once it was clocked in the last 7 days"),
            ("standup {start}", "starts “standup” whatever row is selected"),
        ],
    },
    Topic {
        title: "!fri  !week  !+3",
        note: "a day after ! is a due date: it sets one on a new item, and in a search it lists what is due by that day · !today is the pick for today",
        article: &[
            "A day after `!` is short for `due:`. It can be a day of the week (`!fri`, `!friday`), `!week` for this week's Sunday, `!tomorrow`, `!+3` for a number of days, or a date such as `!2026-12-24`. A day's name means the coming one, today included.",
            "The line both searches and describes the new item, so a day does two things. On the Capture row it becomes the item's due date. In the list it keeps the items due on that day or before it, overdue ones included; items with no due date are left out, and so are the Resume rows.",
            "`!today` is the odd one: it is not a due date. On a new item it puts it on today's list, and in a search it keeps what is picked for today. An item due today is `due:today`.",
            "In Edit… and Edit all… a day sets the due date the same way, and `!none` or `due:none` clears it.",
        ],
        examples: &[
            ("Send the report #work !fri", "the Capture row reads “new task in #work · due” with Friday's date"),
            ("!week", "what is due by Sunday, overdue items included"),
            ("#work !tomorrow", "what is due in #work by tomorrow"),
            ("!today", "today's open picks, like the list with nothing typed"),
            ("#home {all} Edit all… !+7", "every #home item listed is due in a week"),
        ],
    },
    Topic {
        title: "Resume: …",
        note: "a free line is offered again for 7 days, and longer when it repeats or is kept · ↩ opens its menu: Start the clock, Keep it, Drop it · {drop} drops it",
        article: &[
            "The Resume rows clean themselves. A free line is offered for 7 days after the clock last started on it and then leaves the list; its logged time stays. A line that repeats stays longer: one clocked in two different weeks of the last 30 days, such as a standup, is offered as long as that holds.",
            "↩ on a Resume row opens its menu. Start the clock is first, so ↩ ↩ resumes the line; a time at the end of the typed line, such as `-20m`, still says when. Keep it in the list holds a line however long ago it was clocked, and Stop keeping it gives it back to the 7 days. Drop it from the list removes it at once, kept or not, until the clock runs on it again.",
            "{drop} on a Resume row drops the line without the menu. The menu bar offers to resume the same lines and no others.",
            "A line that has left the list is not gone: type it again and the list ends with Start the clock: …, which logs to the same line.",
        ],
        examples: &[
            ("coffee ↩ ↩", "resumes “coffee #break” from now"),
            ("coffee -20m ↩ ↩", "resumes it from twenty minutes ago"),
            ("#work {drop}", "drops the first free line of #work from the list: “Dropped from the list: … · its time stays logged”"),
            ("standup ↩ keep ↩", "“Kept in the list: standup #work”"),
        ],
    },
    Topic {
        title: "mail 14:30 · coffee -20m",
        note: "a time or a span at the end of the line starts the clock back then, so Start comes before any Capture · ↩ on the running row stops it",
        article: &[
            "A time or a span at the end of the line starts the clock in the past: `14:30` for a time of day, `-20m` or `-1h30m` for that long ago. The span may also come first, as in `-1h30m lunch`.",
            "It works on an item and on a free line. Whatever ran until then is cut off at that time. A time that has not happened yet is refused, and the row says so.",
            "Such a line is not offered as a new item. A time as the first word is something else: it sets a reminder.",
        ],
        examples: &[
            ("mail 14:30", "“Start the clock: mail”, from 14:30"),
            ("coffee #break -20m", "logs a break that began 20 minutes ago"),
            ("-1h30m lunch", "lunch since an hour and a half ago"),
            ("passport -10m ↩ ↩", "starts the item “Renew passport” from ten minutes ago"),
        ],
    },
    Topic {
        title: "{capture}  {start}",
        note: "in the list, whatever row is selected: {capture} captures the line as a new item · {start} starts the clock on it",
        article: &[
            "Capture and Start the clock are the last rows of the list. These two keys reach them from any row, without going down.",
            "{capture} captures the line as a new item even when it matches items, names a view or ends with a time. {start} starts the clock on the line as a free line.",
            "In an item's menu both keys do nothing, and {start} on an empty line asks what you were doing.",
        ],
        examples: &[
            ("board meeting notes {capture}", "captures it, although Board is the first row"),
            ("tea {start}", "the panel closes and the notification says “tea from 15:10”"),
            ("standup notes 9:30 {capture}", "a new item with the time in its text"),
        ],
    },
    Topic {
        title: "lunch 30, chat 25, review",
        note: "with nothing running since a stop: fills that unclaimed time in order, and the last part keeps running · the Start rows also offer the whole gap, and the last time the display came on inside it",
        article: &[
            "When nothing has run for 15 minutes since a stop today, the list starts with a row such as “Unclaimed 0:45 since 10:30”. That time can be claimed in three ways.",
            "Start the clock since 10:30, under every start entry or row, logs the whole gap on what you start. … since the display came on starts from the last time the screen woke inside the gap, which is usually when you sat down again.",
            "A split fills the gap in order: parts divided by commas, each ending with its length, such as `45` for minutes, except the last, which takes the rest and keeps running. A split longer than the gap is refused.",
            "With the Daybook program setting, a row under the unclaimed one lays the gap out as a split of what daybook saw: applications, and breaks where you were away. ↩ puts it in the line, to change and then claim.",
        ],
        examples: &[
            ("lunch 45, hallway chat 15, review pr 212", "after a stop at 12:00, typed at 13:10: lunch 12:00–12:45, the chat 12:45–13:00, and “review pr 212” running since 13:00"),
            ("lunch 30, mail", "half an hour of lunch, then mail from there on"),
            ("review pr 212", "its Start rows offer “since 12:00” to claim the whole gap"),
        ],
    },
    Topic {
        title: "+15m tea · 21:00 stand up",
        note: "a time first sets a reminder, shown in big letters when due: +15, +1h30m, +30s, 21:00, 9pm · a time already past means tomorrow",
        article: &[
            "A time as the first word sets a reminder. When it is due, the text fills the screen in Large Type and a notification stays behind.",
            "`+` counts from now: `+15` and `+15m` are minutes, and `+1h30m` and `+30s` work too. A time of day, `21:00` or `9pm`, means today, or tomorrow when it has already passed.",
            "A time at the end of the line is for the clock, so `standup 9:30` is not a reminder.",
        ],
        examples: &[
            ("+15m tea", "“tea” in 15 minutes"),
            ("+1h30m call back the bank", "in an hour and a half"),
            ("21:00 stand up", "tonight at nine, or tomorrow if it is later than that"),
            ("9pm stand up", "the same"),
        ],
    },
    Topic {
        title: "daily 9:00 standup · every 45m water",
        note: "a repeat and a time repeats it: daily, weekdays, weekends, mon,thu 19:00 · every 45m, every 2h · until 18:00, until fri or until a date ends it",
        article: &[
            "A repeat before the time makes the reminder come back: `daily`, `weekdays`, `weekends`, or days by name such as `mon,thu`.",
            "`every` and a span repeats from now on: `every 45m`, `every 2h`. `until` ends a repeat at a time, on a day or on a date.",
            "A repeating reminder is skipped once, or stopped for good, from its menu in `reminders`.",
        ],
        examples: &[
            ("daily 9:00 standup", "every day at nine"),
            ("weekdays 17:30 write the log", "Monday to Friday"),
            ("mon,thu 19:00 training", "on those two days"),
            ("every 45m drink water until 18:00", "every 45 minutes, for the last time before six"),
        ],
    },
    Topic {
        title: "reminders or rem",
        note: "every reminder waiting, next first; words after it narrow · ↩ on one: edit, cancel or skip the next, stop, show now · {all} stops all listed",
        article: &[
            "`reminders`, or `rem`, lists every reminder waiting, the next one first. Words after it narrow the list.",
            "↩ on a reminder opens its menu: Edit…, Cancel it for a single one, Skip the next one or Stop it for a repeat, Stop all with this text, and Show it now. A skipped repeat offers Do not skip the next one. {all} stops everything listed, from the list and from a reminder's menu.",
            "With nothing typed, reminders that are due soon show among the first rows of the list.",
        ],
        examples: &[
            ("rem", "everything waiting"),
            ("rem water {all} ↩", "stops every “water” reminder"),
            ("rem standup ↩ skip ↩", "skips the next standup and keeps the repeat"),
        ],
    },
    Topic {
        title: "undo",
        note: "type it and ↩ takes back the last edit of a block or the last claim",
        article: &[
            "`undo` takes back the last change made to logged time: a block edit, a claim of unclaimed time, a split or a retag. Its row says what would be taken back before you press ↩.",
            "The last 30 changes are kept, so `undo` again goes one further back. Changes to items are not undone this way: reopen, re-edit, take the item off today's list, or restore a dropped one from `+dropped`.",
        ],
        examples: &[
            ("undo ↩", "takes back the last time edit"),
            ("time yesterday {all} #work ↩ undo ↩", "tags yesterday's free lines with #work, then takes that back"),
        ],
    },
    Topic {
        title: "budget week #lexer 10h",
        note: "time you mean to give an area, a ^project or some words every day, week or month · budget alone lists them with what is logged so far · they are meters at the top of the glance · 0 as the length removes one",
        article: &[
            "A budget is time you mean to give something every day, week or month. Write the length last; without a period the budget is weekly.",
            "The target is an area, matched by prefix, a `^project` with its tasks, or plain words, which count every block whose text holds them all. A new budget with the same period and target replaces the old one, and a length of `0` removes it.",
            "`budget` alone lists every budget with the time logged so far, and ↩ on one opens its menu: Change its length…, which puts its line back for a new length, and Remove it. The first letters of `budget` offer the word, as they do for `undo`, `nudges` and `bar`. The glance shows budgets as meters above the timeline. Time is counted when it is shown, so a budget added on Friday already counts Monday's work.",
        ],
        examples: &[
            ("budget week #lexer 10h", "ten hours a week for the area"),
            ("budget day ^shed 45m", "45 minutes a day for a project and its tasks"),
            ("budget month deep work 20h", "blocks whose text holds both words"),
            ("budget #lexer 8h", "weekly; its row then reads “h:mm of 8:00 this week · N%”"),
            ("budget week #lexer 0", "removes it"),
            ("budget ↩ rem ↩", "removes the first budget listed, through its menu"),
        ],
    },
    Topic {
        title: "{all} in time",
        note: "retag every block listed: #area adds it to their free lines, -#area removes it · so time yesterday, {all}, #work tags a day, and time month coffee, {all} a task · undo takes it back",
        article: &[
            "The time view lists the clock's blocks, newest first. ↩ on a block edits it: `start 11:30` and `end 13:30` move its ends, `delete` makes it untracked, and any other text renames a free line. The row says what the edit will do, or why it cannot be done.",
            "With the Daybook program setting, the time daybook saw you at something while the clock logged nothing is listed among the blocks, marked with an eye. ↩ on it asks what to log it on, as in the observed view, and leads back to the blocks.",
            "With nothing typed, a block that has ended also offers Start the clock on it again, which resumes its item or free line from now. A block logged on an item offers Its item…: the item's menu, to rename, finish or pick it, which returns to the blocks.",
            "{all} retags every block listed, in the time view and in the glance alike: `#area` adds the area to their free lines and `-#area` removes it. Blocks logged on items are left alone, since an item's areas are changed by editing the item.",
            "Narrow first, then retag: the first word of the line picks the window and the rest filters. `undo` takes a retag back.",
        ],
        examples: &[
            ("time yesterday {all} #work ↩", "tags every free line of yesterday with #work"),
            ("time month coffee {all} #break ↩", "puts this month's coffee into #break"),
            ("time week #misc {all} -#misc ↩", "takes the tag off again"),
            ("time ↩ end 13:30 ↩", "moves the end of the newest block"),
            ("time yesterday ↩ ↓ ↓ ↓ ↩", "resumes what the newest block of yesterday logged"),
        ],
    },
    Topic {
        title: "observed",
        note: "what daybook saw, stretch by stretch, with where its time is logged · ↩ logs a stretch on a task or a project, or on a new task · {all} logs every stretch listed · what a thing was logged on is suggested the next time · undo takes it back",
        article: &[
            "With the Daybook program setting, the observed view lists what daybook saw you in: an application with its repository or site, from when to when. Each row says whether that time is unlogged, partly logged, or on which task. The first word of the line picks the window, as in the time view, and the rest narrows the list.",
            "↩ on a stretch asks what to log it on: every open task and project is listed, type to find one, and ↩ logs the stretch's time on it. A line that names no item offers New task, which adds it, with `#area` and `^project` if you type them, and logs the time on it. Time already logged in the stretch moves to the item chosen; time around it stays as it was.",
            "{all} asks the same for every stretch listed, so narrow first and then log them together.",
            "What a thing was logged on is remembered and suggested the next time it is seen. A task daybook itself has for a stretch is suggested too, when an item has that name. A suggested item leads the choice, and for {all} the first row logs every unlogged stretch on its own suggestion.",
            "`undo` takes back what was logged last, all its stretches at once.",
        ],
        examples: &[
            ("observed ↩ ↩ tap ↩", "logs the newest stretch on the task found by tap"),
            ("observed mail {all} inbox ↩", "logs every stretch in Mail today on the item found by inbox"),
            ("observed yesterday {all} ↩", "logs yesterday's unlogged stretches on what is suggested for each"),
            ("observed ↩ Fix the gutter #home ↩", "adds the task and logs the newest stretch on it"),
        ],
    },
    Topic {
        title: "nudges",
        note: "type it: turn on or off a notification every few minutes saying what the clock thinks you are doing",
        article: &[
            "`nudges` ↩ turns nudges on, and ↩ again turns them off. A nudge is a notification saying what the clock thinks you are doing, such as “Still on parser · 0:42?”. There is nothing to answer: ignoring a nudge means it is right, and when it is wrong you switch.",
            "When nothing is running, the nudge also names up to three things to take up: today's picks first, then what `next` lists, such as “Nothing running since 09:30. Next: Fix the tap · Water the fern.”",
            "By default one comes every 15 minutes, 09:00–19:00 on weekdays. The settings Nudge every, between and on weekends change that; turn nudges off and on again afterwards.",
            "While nudges are on, the `nudges` row says whether one would come now, and why not if it wouldn't.",
        ],
        examples: &[
            ("nudges ↩", "“Nudges on: every 15 min, 09:00–19:00 weekdays”"),
            ("nudges", "while they are on: whether one would come now"),
        ],
    },
    Topic {
        title: "bar",
        note: "type it: install the SwiftBar plugin that shows the running task, or unclaimed time, in the menu bar",
        article: &[
            "With SwiftBar installed, `bar` ↩ installs a plugin that keeps the clock in the menu bar: the running task and its time, or the unclaimed time since the last stop.",
            "Unclaimed time turns grey, yellow, orange and then red over the Unclaimed ladder setting, 15, 30, 45 and 60 minutes by default. The plugin's menu stops the clock, resumes recent tasks and lists reminders. Of the free lines it resumes only those the list offers as Resume rows.",
            "Run `bar` again after changing the ladder or its sounds.",
        ],
        examples: &[("bar ↩", "installs or refreshes the plugin")],
    },
    Topic {
        title: "demo",
        note: "type it: switch to made-up data that shows every feature, and back to your own",
        article: &[
            "`demo` ↩ switches to the demo: a few dozen made-up items in several areas and two projects, five weeks of logged time with the clock running, budgets, reminders, Resume lines and one block edit waiting for `undo`. Every view has something to draw, and the examples of this help and of the manual find what they name, so anything can be tried without touching your own data.",
            "While the demo is on, everything reads and writes it: the panel, Alfred's line, the menu bar and the terminal. The bottom right says Demo data, and with nothing typed the list ends with the word `demo`. Your own files are not read or written meanwhile, with one exception: your own reminders keep firing. The demo's reminders are only listed and never fire.",
            "Inside the demo, `demo` ↩ leaves it: your own data is back as you left it, and the demo goes, with whatever you changed in it. The second row, Make the demo anew, throws the changes away and counts the made-up days from now, for a demo left on overnight.",
            "The demo is a folder named demo inside your data folder, with the same files as your own, so it can be read to see how each feature is stored. A folder of yours with that name is never touched: the switch is refused until it is moved.",
        ],
        examples: &[
            ("demo ↩", "switches to the demo; the list then leads with its running clock"),
            ("glance month", "inside the demo: five weeks of made-up days, as a calendar"),
            ("demo ↩", "inside the demo: back to your own data"),
            ("demo ↓ ↩", "inside the demo: makes it anew, counted from now"),
        ],
    },
    Topic {
        title: "⌥↑  ⌥↓  or  ⌃,  ⌃.",
        note: "in glance and time: one day, week or month earlier or later, whichever the line shows · also typed: yesterday, -3, 2026-11-27, lastweek, 2026-W47, lastmonth, 2026-10",
        article: &[
            "In the glance and in the time view, the first word of the line picks the window and the rest filters. A day is `today`, `yesterday`, `-3` or a date; a week, Monday to Sunday, is `week`, `lastweek` or `2026-W47`; a month is `month`, `lastmonth` or `2026-10`.",
            "⌥↑ steps one window earlier and ⌥↓ one later: a day, a week or a month, whichever the line shows. ⌃, and ⌃. do the same. Stepping never goes past today.",
            "The glance draws a day as a timeline to the minute, a week as a lane per day and a month as a calendar shaded by hours. ↩ in the glance lists the same blocks in `time`, to edit them.",
        ],
        examples: &[
            ("glance ↩ ⌥↑", "yesterday at a glance"),
            ("glance week #work", "this week's #work time, and ⌥↑ moves to `lastweek`"),
            ("time -3", "the blocks of three days ago"),
            ("time 2026-W47 coffee", "the coffee of that week"),
        ],
    },
    Topic {
        title: "work and other",
        note: "the glance, the board and the timeline set the time in your work areas against everything else: a bar with both times and their shares",
        article: &[
            "Every glance page has a bar under the total, split in two: the time in your work areas, and everything else. Under it are both times and their shares. A day, a week and a month each split their own window, and a filter in the line narrows the bar with the rest of the page.",
            "The board and the timeline lead with the same bar twice, for today and for this week. There it counts all the time logged, whatever the line filters.",
            "What counts as work is the Work areas setting, `#work` and `#w` by default. Name several areas to count them together; tag aliases apply, so `#w` is read as the area it stands for. A block counts as work when any of its areas is one of them.",
        ],
        examples: &[("glance ↩", "today's work against the rest, under the total"), ("glance week", "the same for this week"), ("board ↩", "today and this week, above the columns")],
    },
    Topic {
        title: "keys of your own",
        note: "{capture}  {start}  {all}  {done}  {today}  {edit}  {drop}  {back}  {close} are settings: change them in the workflow's configuration, under Key: …",
        article: &[
            "Nine keys are settings, since another app may already take them: the keys that capture the line, start the clock on it, open the menu for everything listed, mark done, put on today's list, edit, drop, step back and close the panel. Each has a field in the workflow's configuration, such as Key: done. The hints, the bottom line and this help name whatever key is set there.",
            "A key is written as its modifiers and then the key itself, in glyphs, so `⌃⌥D` is Control, Option and D. The description under each field has the glyphs to copy. Reopen the panel after a change.",
            "The arrows, ↩, ⇥, ⎋, ⌃[ and the keys that step through days are not settings.",
        ],
        examples: &[
            ("Key: done = ⌃⌥D", "`⌃⌥D` marks the selected item done, and every hint that named the old key names this one"),
            ("? keys", "this line, with the nine keys as they are set now"),
        ],
    },
    Topic {
        title: "{close}",
        note: "close the panel from anywhere",
        article: &[
            "{close} closes the panel from any view, menu or edit, without stepping back first. ⎋ closes it too, from anywhere but the field of Edit…, where it cancels the edit. Nothing is lost: the line only searches, and an edit that was not saved with ↩ changes nothing.",
            "The panel also closes by itself once the clock is started or stopped.",
        ],
        examples: &[],
    },
    Topic {
        title: "⌃[",
        note: "one step back from a menu, an edit, the help or a view · ← does the same · in the list ⌃[ closes the panel and ← does nothing · ⎋ always closes it",
        article: &[
            "⌃[ goes one step back, and ← and {back} do the same, while → enters like ↩. The two arrows do not move the cursor in the line; in the field of Edit… they do. One step back leads from a menu, Edit all… or a block's edit to where it was opened, the list, stats or `next`, with the line as it was, from a view to the menu that opened it, or else to the list with the view's filter kept in the line, and from a help article to the help.",
            "Two steps back are remembered where a view opened another: the blocks listed from the glance return to the glance, and a block's edit or a retag returns to the time view. A project's tasks, opened from its menu, return to that menu while the line is as it was. In the list itself ⌃[ closes the panel, and ⎋ closes it from anywhere.",
        ],
        examples: &[
            ("board ↩ #w ⌃[", "back in the list, with `#w` still in the line"),
            ("passport ↩ ⌃[", "leaves the item's menu and changes nothing"),
        ],
    },
    Topic {
        title: "Drag on the board",
        note: "with the mouse: a card to another area, into or out of a project, up or down, or onto task, idea or project above the columns · double-click a card to edit it",
        article: &[
            "The board is the one view worked with the mouse. Every item is a card, and a project is a card that holds its tasks of the same area. Pick a card up and a blue line shows where it would land.",
            "Dropped in another column, the card changes area: the area it was dragged from is swapped for the new one, and its other areas stay. A project takes along the tasks drawn inside it.",
            "Dropped on a project, the card becomes one of its tasks, at the place of the blue line. Dragged out of a project to anywhere else in a column, it leaves the project. A task whose project is in another column is drawn on its own, and it keeps its project when it moves.",
            "Dropped higher or lower, the card keeps that place. A column you have ordered once stays in your order, and what is added later comes after it. The order is the board's: the list and the other views sort as before.",
            "Dropped on task, idea or project above the columns, the card becomes that kind. A task or an idea made a project leaves the project it was in.",
            "Double-click a card to change its text or anything else about it: the item opens in the field of Edit…, over the board, where ↩ saves and ⎋ cancels, and the board stays behind it.",
            "The line still filters the board while you drag. The bottom line says what each drop did, and `undo` does not take a drop back: drag the card back instead.",
        ],
        examples: &[
            ("board ↩", "the columns; drag a card from #home to #work and it is in #work"),
            ("board #home ↩", "only #home; drag its cards up and down into the order you want"),
            ("board !idea ↩", "only the ideas; drop one on task above the columns once it is something to do"),
            ("^shed {all} board ↩", "the shed and its tasks; drag a task out of the project, or another one in"),
        ],
    },
    Topic {
        title: "stats, board, timeline, glance, time, help or ?",
        note: "type one and it is a row; ↩ opens it · words after it filter it: time yesterday · ? word or help word explains that word right in the list · ↩ on a help line opens its article · with a chat model set, ? and a whole question is put to it",
        article: &[
            "Type a view's name and it is a row; ↩ opens it. Inside a view the line filters what it shows, and ⌃[ returns to the list and keeps that filter.",
            "The filter can follow the name in the same line: `time yesterday`, `glance week #work` or `board #w` lead the list with a row such as Time: yesterday, and ↩ opens the view already filtered.",
            "`stats` keeps the list and fills the pane with bars. `board` is a column per area, with cards to drag. `timeline` opens a window of its own with time across and areas down, and a bar per item from its start day to its due day. `glance` draws where the time went, and `time` lists the clock's blocks. `next` lists what waits to be taken up and has a topic of its own.",
            "`?` or `help` lists these lines. `? word` explains a word right in the list, above the usual rows. ↩ on a help line opens its article, like this one, and typing there searches the help again.",
            "With a chat model server in the workflow's configuration, a question after `?` that no line holds word for word is put to the model, and so is one typed in the help. The list says Asking the chat model… and, a moment after you stop typing, shows up to three lines of this help, the best first. The model writes nothing of its own, and an answer is kept for the next time. `help` and words never reach the model, so a task that begins with help stays here.",
        ],
        examples: &[
            ("board ↩ #w", "only the areas that start with w"),
            ("board #w ↩", "the same in one line"),
            ("? undo", "the help on undo as the first row; ↩ opens its article"),
            ("? ↩ retag ↩", "the help narrowed to retagging, then that article"),
            ("? how do I move a task to another day", "with a chat model set: the help lines it finds for the question"),
        ],
    },
];

pub fn view_named(name: &str) -> Option<&'static View> {
    VIEWS.iter().find(|view| view.name == name)
}

fn asked(typed: &str) -> String {
    let word = typed.trim().to_lowercase();
    match word.as_str() {
        "?" => "help".to_string(),
        "ribbon" => "glance".to_string(),
        _ => word,
    }
}

pub fn exact(typed: &str) -> Option<&'static View> {
    view_named(&asked(typed))
}

// "help word" explains the word in the list instead, and a line that begins with "next" is more often a new item
const TAKE_NO_FILTER: [&str; 2] = ["help", "next"];

pub fn with_filter(typed: &str) -> Option<(&'static View, &str)> {
    let (first, rest) = typed.trim().split_once(char::is_whitespace)?;
    let view = exact(first).filter(|view| !TAKE_NO_FILTER.contains(&view.name))?;
    Some((view, rest.trim_start()))
}

pub fn rough(typed: &str) -> Vec<&'static View> {
    let word = asked(typed);
    let begins = |view: &&View| word.chars().count() >= 2 && view.name.starts_with(&word) && view.name != word;
    VIEWS.iter().filter(begins).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(views: Vec<&View>) -> Vec<&str> {
        views.into_iter().map(|view| view.name).collect()
    }

    #[test]
    fn every_topic_has_an_article_worth_opening() {
        for topic in &TOPICS {
            assert!(topic.article.len() >= 2, "{:?} should have an article of at least two paragraphs", topic.title);
            assert!(topic.article.concat().chars().count() > 2 * topic.note.chars().count().min(120), "the article on {:?} should say more than its line", topic.title);
            for part in topic.article.iter().chain(topic.examples.iter().map(|(_, does)| does)) {
                assert_eq!(part.matches('`').count() % 2, 0, "every backtick in {part:?} should be closed");
            }
        }
    }

    #[test]
    fn what_is_typed_gets_examples() {
        let keys_only = ["{close}"];
        for topic in &TOPICS {
            assert_eq!(topic.examples.is_empty(), keys_only.contains(&topic.title), "{:?} should have examples unless it is a single key", topic.title);
            for (typed, does) in topic.examples {
                assert!(!typed.trim().is_empty() && !does.trim().is_empty(), "an example of {:?} should say what to type and what it does", topic.title);
            }
        }
    }

    #[test]
    fn topics_are_told_apart_by_their_titles() {
        let titles: std::collections::BTreeSet<&str> = TOPICS.iter().map(|topic| topic.title).collect();
        assert_eq!(titles.len(), TOPICS.len(), "every topic should have a title of its own");
    }

    #[test]
    fn finds_a_view_by_its_whole_name() {
        for (typed, expected) in [("stats", Some("stats")), (" Board ", Some("board")), ("?", Some("help")), ("help", Some("help")), ("sta", None), ("stats now", None), ("time", Some("time")), ("ribbon", Some("glance")), ("next", Some("next")), ("nex", None)] {
            assert_eq!(exact(typed).map(|view| view.name), expected, "exact({typed:?}) should be {expected:?}");
        }
    }

    #[test]
    fn reads_a_view_and_its_filter_from_one_line() {
        for (typed, expected) in [
            ("time yesterday", Some(("time", "yesterday"))),
            (" Glance  week #work ", Some(("glance", "week #work"))),
            ("ribbon lastweek", Some(("glance", "lastweek"))),
            ("stats now", Some(("stats", "now"))),
            ("board #w", Some(("board", "#w"))),
            ("next #w", None),
            ("next steps for the parser", None),
            ("next", None),
            ("time", None),
            ("time ", None),
            ("timer yesterday", None),
            ("sta now", None),
            ("help clock", None),
            ("? clock", None),
            ("", None),
        ] {
            assert_eq!(with_filter(typed).map(|(view, filter)| (view.name, filter)), expected, "with_filter({typed:?}) should be {expected:?}");
        }
    }

    #[test]
    fn offers_views_from_two_letters_on() {
        for (typed, expected) in [("st", vec!["stats"]), ("ti", vec!["timeline", "time"]), ("gl", vec!["glance"]), ("s", vec![]), ("stats", vec![]), ("he", vec!["help"]), ("ne", vec!["next"]), ("next", vec![]), ("xyz", vec![])] {
            assert_eq!(names(rough(typed)), expected, "rough({typed:?}) should offer {expected:?}");
        }
    }
}
