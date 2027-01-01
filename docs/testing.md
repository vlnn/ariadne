# First-session test

Run in order; each step sets up the next. About twenty minutes. `cargo test` in `rust/` covers the helper and the wrapper script; this list covers what only Alfred can show. How each feature works is in [manual.md](manual.md).

## Setup

0. **Rename:** this build is a new workflow called Ariadne. Delete the old Areas workflow in Alfred, and either move `~/areas` to `~/ariadne` or set **Data folder** to where your files are. With neither done, the panel says where the data still is.
1. **Import** `Ariadne-<version>.alfredworkflow` over the old one. The configuration keeps your data folder.
2. **First launch:** `ari` ↩. The panel opens inside Alfred with "Loading…" in the list. About a minute later the list and the right pane fill in.
   - Typing while it compiles shows "Compiling the helper…" and must not freeze Alfred.
   - A red line at the bottom means the build or the helper failed; it names the log or the command to run by hand.
3. **Reopen:** ⎋, then `ari` ↩. The list should be there at once.

## Search

4. **Default list:** with nothing typed, the list holds today's open picks and, under them, one row "Next: N waiting" whose second line names the first suggestion and its reason. The bottom right says "N found · Today". `+sug` lists the suggestions with their reasons ("carried over from …", "due in 2 d", "oldest in #home").
5. **Filtering:** each keystroke narrows the list.
   - `#home` shows open items in that area; `#home #work` shows either.
   - `#w` shows items of every area starting with w (`#work`, `#week`, …); a ⌘⇧↩ export of that list has one section per such area.
   - `!idea` and `!project` show only that kind. `!i`, `!p` and `!t` do the same; `Loose thought !i` offers to capture a "new idea".
   - `+all` shows every open item, `+today` today's picks including finished ones, `+sug` suggestions only, `+dropped` dropped items, `+done` finished items newest first.
   - `zzz +all` shows "Nothing here".
4a. **Second hotkey:** give the second panel hotkey a key and press it. The line is empty with the cursor in it, `#w` is shown at the right end of the line, and the list holds only areas starting with w. Type `Buy stamps`: the Capture row says "new task in #work" (or your alias), and ↩ saves it there. `mail 14:30` offers to start "mail #w" from 14:30. Type `timeline week #home`, ↩: the panel closes and a window opens on this week with `#home` in its filter and only that row. Clear the filter and press Month: areas down, a bar per item, the stronger shade where the clock was on it. Drag the right end of an open bar two days to the right: a label names the new due day, and on release the line under the toolbar says "Moved: …" and the bar is two days longer. Drag a bar's left end past its tick: the label says it cannot start after it is due, and nothing changes. Drag a bar down into another area's row: the row lights up, the label says `#from to #to`, and on release the bar is in that row. Pinch into one hour of today: only the rows the clock was on in that hour stay. Resize the window: the timeline fills it. With the window open, add an item in the panel: it appears in the window within a second or two.
4b. **Next hotkey:** give the fourth hotkey, the one noted "Opens Ariadne in next", a key and press it. The panel opens with the suggestions listed, the line empty with a hint that starts "↩ starts the clock", "N waiting · Next" at the bottom right and the overview in the pane. Type `#home`: the list narrows. ⌃[: the list, with `#home` in the line. If the panel opens on the usual list instead, the hotkey's variable is not reaching the panel: note it.
4c. **Next, its keys:** in the list, ↩ on "Next: N waiting" opens the same view. ⌘K on the first row: the bottom left says "Dropped: … · +dropped lists it", the row is gone and the view is still Next. ⌘T on the next row: it leaves too, and the list shows it as today's pick afterwards. ⌘↩ on a row opens its menu, and ⌃[ returns to Next. ↩ on a row: the panel closes and the notification says "… from HH:MM". Reopen with `ari`: that item is the running row and on today's list. Type `next steps`: no view row leads the list and the Capture row offers "next steps" as a new task. Restore what you dropped from `+dropped`.
4d. **⌘K in the list:** select an item you can spare and press ⌘K: it is dropped and the line stays as typed. If ⌘K does nothing at all, Alfred keeps that key for itself: note it.
4e. **Keys of your own:** in the workflow's configuration set **Key: done** to `⌃⌥D` and reopen the panel. The pane's keys for an item read "⌃⌥D done", `?` lists "keys of your own" with ⌃⌥D in its line, ⌃⌥D on an item marks it done, and ⌘D does nothing. If the hint names ⌃⌥D but only ⌘D acts, or neither does, Alfred is not filling the shortcut from the setting: note it. Set the field back to `⌘D`.
5a. **Bare symbols:** `#` lists every area ("N open · N today") and then every open item; `#w` only the areas starting with w and their items; ↩ on an area row completes it in the line. `#w` ⇥ extends the line to the first area listed, and to the selected one after ↓; no tab is left in the line. A word from an item, then ⇥: the line becomes that item's text; after ↓ it becomes the selected item's. `#zzz` ⇥: the bottom line says "Nothing to extend “#zzz” to". ⌃I does all of this too: if ⇥ does nothing at all and ⌃I works, Alfred is not passing ⇥ to the panel. A tag used only on the clock is listed under `#` as "nothing open". `^` lists every project with its progress, then the items inside projects. `!` lists the three kinds, `+` the four lists.
6. **Selection:** ↑ ↓ move through the list while the cursor stays in the search line. The top of the right pane follows: text, areas, due date, status, and the keys for that row. ↑ on the first row selects the last one, and ↓ there returns to the first.
7. **Launch with a filter:** close, then `ari #home` ↩. The line is pre-filled and the list filtered.

## Capture

8. Type `Try the panel #test due:+2 !today`. The last row reads "Capture: Try the panel" with "new task in #test · due … · on today's list".
9. ↓ to that row, ↩. The line clears, the bottom left says "Captured task “Try the panel” in #test", and `#test` appears among the areas on the right.
9a. **Line keys:** type a word that some items share, then more words, and press ⌘↩ with an item selected: the line is captured, not the item's menu opened. Type `coffee -20m`: the first row is "Start the clock: coffee" with "from HH:MM" and there is no Capture row. Type `tea` and press ⌥↩ with any row selected: the panel closes and the notification says "tea from HH:MM". If ⌥↩ puts a line break in the field or opens the ⌘⇧↩ menu instead, note it. ⌥↩ on an empty line shows a red "Type what you were doing before the time". In an item's menu both keys do nothing.
10. From Alfred's normal line type `ari Loose thought`: Alfred's own list shows "Capture: Loose thought", "Start the clock: Loose thought" and, last, "Open Ariadne". ↩ on Capture: Alfred closes and a notification says "Captured task …"; `ari #inbox` then shows it.
10b. `ari` and a word from an existing item, then `-10m`: the item's row says "↩ start the clock from HH:MM"; ↩ starts it and the notification says so. `ari #` lists the areas and ↩ (or Tab) on one completes the line. `ari glance` ↩ opens the panel on the glance row. ⌘↩ on any row opens the panel with the line as typed.
10c. `ari` and ↩ with nothing typed opens the panel; the rows listed under "Open Ariadne" match the panel's own list, today's picks and "Next: N waiting". ↩ on that row opens the panel with `next` in the line, and a second ↩ opens the view.

## Item menu (↩)

10a. ↩ on an item that has time logged, from the list or from `stats`: the right pane switches to TIME ON IT (today, this week, in all) and LAST 7 DAYS; for a project it adds TIME ON ITS TASKS. ⌃[ brings the overview back.
11. `ari`, type `try`, ↩ on the item. The list becomes its actions: Start the clock, Take off today's list, Mark done, Drop, Edit…, Copy its text, Everything listed…. The line is empty, its placeholder says "Pick what to do…", and the bottom right says "Actions for: Try the panel".
12. Type `dr`: only Drop remains. ⌃[: back to the list with `try` in the line again. ⌘. does the same as ⌃[ here; ⎋ and ⌘W close the panel from anywhere.
13. ↩, ↓, ↩ (the second entry): bottom left says "Off today's list: Try the panel", and the row loses "today".
14. ↩, ↓ ↓, ↩ (Mark done): the item leaves the open list. `+done` shows it first; its menu starts with Reopen. Reopen it.
15. ↩, Copy its text, then paste somewhere: the item's text.
15a. **Item keys:** with the item selected in the list, ⌘T: "On today's list: Try the panel", and the line still holds `try`. ⌘T again takes it off. ⌘E: the item opens in the edit sheet; ⎋ cancels. ⌘D: "Done: Try the panel"; on `+done`, ⌘D on it says "Reopened: …". ↩ on the item, then ⌘D inside its menu marks it done too; reopen it. Type new words so that Capture is selected and press ⌘D: a red "Select an item first…" and nothing is captured. If any of the three keys does something else in the field (⌘E and ⌘T have meanings in macOS text fields), note which.

## Menu for everything listed (⌘⇧↩)

16. Type `#home`, ⌘⇧↩. Entries carry counts: "Put on today's list: N items", "Mark done: N items", "Drop: N items", then Edit all…, Copy their text, PDF, Markdown, Org, and Board / Timeline / Stats / Next of these. If ⌘⇧↩ opens one item's menu, try ⌘⇧↩ and note it.
17. ↩ on "Put on today's list". Bottom left reports the count; every `#home` row shows "today"; the right pane's "on today's list" number and the `#home` line follow.
18. ⌘⇧↩, "Take off today's list": back to before.
19. ⌘⇧↩, "PDF overview for the tablet": a PDF opens with only the `home` section, a box per task, a triangle per project, a dash per idea. It is in `<data folder>/export/`.
20. ⌘⇧↩, Markdown, then Org: each opens a file of the same items.
21. With "PDF send command" set in the configuration, the PDF entry runs it and the bottom left says "Sent …" without opening the file.

## Editing

22. ↩ on an item, Edit…. A sheet comes down over the panel with one text field that has the focus and holds the item, e.g. `Try the panel #test due:2026-12-01`; under it "Save: Try the panel · task in #test". This is the first sheet the panel opens inside Alfred: if none appears, or the field has no focus, note it and stop here.
22a. In the field, ← and → move the cursor one character and neither closes the sheet nor saves; ⌥← ⌥→ step by a word; ↑ ↓ do not move the list behind. If an arrow steps back or opens a menu, the panel's keys reach the sheet: note which.
23. Change the text, add `#extra`, delete the `due:` word. The line under the field previews "task in #extra #test". ↩: the sheet closes, bottom left says "Saved: …", and the list shows the new text, both areas, no due date. Empty the field but for `#test` and ↩: the sheet stays, with a red line and a sound. ⎋ instead of ↩ closes the sheet only, changes nothing, and leaves the panel where it was; a second ⎋ closes the panel.
24. Delete all the text in an edit: the row says "Nothing to save yet" and ↩ does nothing.
25. `!idea`, ⌘⇧↩, Edit all…. The row asks what to change. Type `#someday -#inbox due:none`: it reads "Change N items" with "add #someday · remove #inbox · clear the due date". ↩, then check `#someday` lists them and `items.edn` shows the new areas.
26. ⌘⇧↩, Copy their text, paste somewhere: one line per listed item.

## Help and views

27. Type `?`: one row, Help. ↩: the guide lines, then Stats, Board, Timeline. Type `edit`: only the Edit… line remains. ⌃[ returns to the list.
27b. **Articles:** `?` ↩, type `undo`, ↩ on the first row: the list gives way to a page headed "undo" with its line, paragraphs and EXAMPLES; the right pane names the topic, the bottom right says "Help · undo", and `undo` is still in the line. ⌃[: the help again, narrowed to `undo`. ↩ once more, then type a letter: the help is back, narrowed by the new line. From the list, `? undo` ↩ opens the same article and ⌃[ returns to the list with `? undo` in the line. Things to judge by eye: whether a long article (`budget`) scrolls with the trackpad while the cursor stays in the line, and its colours against the theme.
27a. Type `? undo`, then `help undo`: the help on undo is the first row, with the capture and start rows still at the end. Type `help sara with jokes`: no help rows, and the first row offers to capture exactly that.
28. Type `sta`: Stats is offered after any matching items. Type `stats`: it is the first row. ↩: the list shows every open item and the right pane fills with OPEN BY AREA, OPEN BY KIND, OPEN BY DUE DATE, DONE PER WEEK, OLDEST OPEN. Type `#home`: list and bars narrow together. ↩ on an item still opens its menu.
29. Type `board`, ↩: the list is replaced by one column per area with its open items; overdue dates are red, today's picks have a sun. Type `#w`: only the areas starting with w remain. ⌃[: back to the list, with `#w` still in the line.
29a. **Dragging on the board:** none of this can be tested outside Alfred, so note anything that differs. In `board`, pick a card up: it follows the pointer, the window does not move, and a blue line shows where it would land. Drop it in another column: the board is drawn again with the card there, the bottom line reads "Moved to #area: …", and the list (⌃[) shows the item in the new area. If the canvas goes blank and stays blank, or nothing happens on a drop, note it: the drop did not reach the helper.
29b. Drag a task onto a project: it is drawn inside the project, and the bottom line reads "Moved into ^project: …". Drag it out, below the project: "Moved out of its project: …". Drag the project to another column: the tasks drawn inside it go along.
29c. Drag a card up and down in its column: it stays where it was dropped, after ⌃[ and `board` ↩ too. Drop a card where it already is: nothing is drawn again.
29d. Drag an idea onto **task** above the columns: its mark changes and the bottom line reads "Now a task: …". Drag a project onto a project: the line shows only the top level of the column, never the inside of the other project.
29e. Type `#w` in the board and drag a card inside what is left: the board comes back still filtered. Scroll a long board down, drop a card: the board comes back at the same place. After a drop, type a letter: does it reach the line, or does the board keep the keyboard until the line is clicked?
29f. Open `glance`, `timeline` and a help article after a drop: each draws as before and the bottom line stays quiet.
29g. Double-click a card: the edit sheet comes down over the board, which stays drawn behind it at the same scroll, with the item in the field. Can you type at once, or does the field need a click first? Change the text, ↩: the sheet closes, the board shows its filter and the new text, and the bottom line reads "Saved: …". Double-click again, ⎋: the sheet closes and the board is unchanged, not blank. Double-click a column's heading: nothing happens.
29a. **A view and its filter in one line:** type `time yesterday`: the first row is "Time: yesterday" and it is selected. ↩: the time view opens with `yesterday` in the line and yesterday's blocks listed. ⌃[, then `glance week #work` ↩: the glance draws the week for `#work`, and ⌥↑ steps to last week. From Alfred's own line, `ari glance week` shows "Glance: week" first; ↩ opens the panel on that row and a second ↩ opens the glance.
30. Type `timeline`, ↩: areas down and this month across, a bar per item, the stronger shade where the clock was on it. Press Week, then drag the right end of an open bar two days to the right: a label names the new due day, and on release the notice says "Moved: …" and the bar is two days longer in the same view. Drag a bar's left end past its tick: the label says it cannot start after it is due, and nothing changes. Drag a bar down into another area's row: the row lights up, the label says `#from → #to`, and on release the notice says "Moved to #…" and the bar is in that row. Double-click a bar: its edit sheet opens, and ↩ leads back to the timeline. Press + beside the scales, or ⌘-scroll or ⌥-scroll, into one hour of today: only the rows the clock was on in that hour stay. Type `timeline week #work`, then ⌥↓ twice: the line names a week ahead and only `#work` is drawn. ⌘⇧↩ there opens the menu for those items.
31. `#home`, ⌘⇧↩, "Board of these": the board opens already filtered to `#home`.
32. Things to judge by eye: the web view's background against Alfred's theme, whether the list shows through or flickers when a view opens or closes, and whether heading rows in the stats pane look like headings.

## Projects

P1. Capture `Rebuild shed !project #home`. Then type `Buy timber ^shed`: the capture row reads "new task · in ^Rebuild shed". ↩, and the new task has `#home` without your typing it.
P2. Type `Buy sail ^yacht`: the row says no project matches, and ↩ does nothing.
P3. `^shed`: the project first with "0 of 1 done", then its task with "^Rebuild shed". `!project` lists only projects.
P4. ↩ on the project, "Its tasks…": the line becomes `^rebuild-shed` and lists the same. A row "Add a task to Rebuild shed…" sits under the project; ↩ on it opens the same empty line. ↩ on the project again: "Add a task…" is the first entry, above Start the clock. ↩ on it: the line empties and one row waits for text. Type `buy paint`: the row reads "Add to Rebuild shed: buy paint". ↩: the project's tasks are listed with the new one, and ⌃[ from the empty line adds nothing.
P5. ↩ on the task, Edit…: the field ends with `^rebuild-shed`. Delete that word, ↩: the task no longer shows the project. Put it back with ⌘⇧↩ on a search that lists it, Edit all…, `^shed`.
P6. Mark the task done: the project row reads "1 of 1 done". With time logged on the task, the project's details in the right pane end with "h:mm on its tasks".
P7. `items.edn`: the task has `:project "<the project's id>"`.

## The clock

C1. ↩ ↩ on an item. Bottom left: "… from HH:MM". The list returns to its start with a first row "▶ …" that counts up, the item carries "today", and the right pane's first line reads "▶ … since HH:MM · 0:00 logged today".
C2. ↩ ↩ on another item: the first row changes to it, and the one before is the second row with "the clock was on it from HH:MM". ↩ ↩ on that second row switches back. That row is offered for 7 days after its clock; a free line that repeats or is kept stays longer.
C3. Type `coffee #break -20m`: the last row reads "Start the clock: coffee #break" with "from HH:MM · ends …" twenty minutes ago. ↩ starts it. Type `coffee` later: "Resume: coffee #break" is offered with its time today. ↩ on it opens its menu with Start the clock, Keep it in the list and Drop it from the list; ↩ again resumes it and the panel closes.
C3a. **Resume rows clean up:** type `coffee`, ↩ on "Resume: coffee #break", then Keep it in the list: "Kept in the list: coffee #break", and the row now starts with "kept". Open the menu again: the entry reads Stop keeping it. Select the row and press ⌘K: "Dropped from the list: coffee #break · its time stays logged", the row is gone and the list ends with "Start the clock: coffee". `time` still shows the coffee blocks. If you have a free line last clocked more than 7 days ago and only in one week, type its words: no Resume row is offered for it. The menu bar's Resume rows show no dropped line either.
C4. Search an item with a time, `try 9:05`, ↩: the first entry says "from 09:05". With a time still ahead (`try 23:59`) it says that time has not happened yet and ↩ does nothing.
C5. With nothing typed, ↩ on the "▶" row: "Stopped … · h:mm", and the right pane says "Nothing running".
C6. Give the workflow's stop hotkey a key, start something, press it outside Alfred: a notification says what stopped.
C7. Start an item, then mark it done from its menu: the clock stops with it.
C8. `stats`: the right pane leads with TIME TODAY and TIME THIS WEEK per area; `stats #home` narrows them. An item's details in the right pane end with "h:mm today · h:mm in all".
C9. `journal.edn` beside `items.edn` has one line per transition: `:item`, `:line` or `:stop`.
C11. `time`, ↩: today's blocks, newest first, each "HH:MM–HH:MM · h:mm · task"; the right pane shows TIME BY AREA and TIME BY TASK. Type `week`: a BY DAY section appears; `week #home` narrows list and bars; `yesterday` and `2026-11-28` show those days.
C12. ↩ on a block: its `start`, `end` and `delete` rows, then "Start the clock on it again" for a block that has ended, and "Its item…" on an item's block or "any other text" on a free line. Its item… opens the item's menu, and ⌃[ there returns to the blocks. Type `end ` and a time ten minutes before its end: the row reads "End … at … instead of …". ↩: back in the time view with the shorter block and the sentence at the bottom left.
C13. On the same block type `start 00:01` (before the block in front of it): one row says why it cannot be done, and ↩ does nothing. `delete` then ↩ removes a block.
C14. ⌃[ to the list, type `undo`: "Undo: Delete …". ↩ brings the block back; `undo` again takes back the earlier edit; a third time says "Nothing to undo".
C15. Stop the clock and wait 15 minutes (or set the last `:stop` in `journal.edn` back by 20 minutes). `ari`: the first row reads "Unclaimed 0:20 since HH:MM". ↩ on an item: under "Start the clock" there is "Start the clock since HH:MM · the whole gap". Free text shows the same as a second start row.
C16. With a gap again, type `lunch 10, chat 5, review`: one row "Claim since HH:MM" laying out the three parts. ↩ logs them, and review keeps running. `undo` takes the whole claim back. With something running, the same line says there is no unclaimed time to split.
C17. Leave the panel open for a minute with the clock running: the right pane's first line advances.
C18. ⌘⇧↩ → PDF: the last section is "Time this week" with a line per area.
C19. `glance`, ↩ (`ribbon` still offers it): the total logged today in large figures, tiles for untracked time and what is running, one timeline from 06 to 22 with blocks at their minutes and a mark at now, bars by area, project and task, then the blocks. Does the page sit on your Alfred theme's background, in the right light or dark? Point at a block: a tooltip names it. Leave it open over a minute boundary with the clock running: the total and the now mark advance without the page jumping.
C0. Start the clock from an item's menu, on a free line, and with a claim; stop it from the running row and from a menu: each time the panel closes and a notification says what happened. Capturing, marking done and editing leave it open.
C19c. In the glance press ↩: the same window's blocks are listed; ↩ on one: the status names the block and its times, and the first rows are its own `start HH:MM` and `end HH:MM`; ↩ on one of them puts it in the line, change the time, ↩ applies it. Without editing, ⌃[ returns to the glance.
C19a. In the glance type `week`: a lane per day with totals, the average per logged day. `week #work` keeps only that area, and the colours of what remains do not change. `month`: a calendar shaded by hours with weekly sums; today is outlined. An area has the same colour on all three pages.
C19b. Stepping: with the glance on today press ⌥↑: the line becomes `yesterday` and the page follows; again: a date. ⌥↓ comes back and stops at `today`. Try ⌃, and ⌃. for the same. On `week` and `month` the keys step by week and by month (`lastweek`, `2026-W47`, `lastmonth`, `2026-10`). The same keys step the `time` view. Tell me which of the two pairs work, and whether ⌥↑/⌥↓ are missed for moving the cursor.
C20. Set **Tag aliases** to `w=work`. Start `mail #w`: the running row and `journal.edn` say `mail #work`. Capture `Plan #w`: it lands in `#work`.
C21. Type `nudges`, ↩: "Nudges on: every 15 min, 09:00–19:00 weekdays"; macOS may ask whether osascript may control Alfred. Type `nudges` again without pressing ↩: the row says "they are on" and either what a nudge would say right now or why it is quiet. Within the hours, a quarter of an hour after your last switch, a notification says "Still on … · h:mm?" or "Nothing running since …"; with nothing running and items picked for today or waiting in `next`, it goes on "Next: …" with up to three of them. `nudges`, ↩ again: "Nudges off", and `~/Library/LaunchAgents/me.vlnn.ariadne.nudge.plist` is gone. Terminal: `ariadne nudge` prints what a nudge would say now, or nothing.
C22. With SwiftBar running, type `bar`, ↩: "Menu bar plugin installed · …/ariadne.30s.sh". The menu bar shows the running task and its time; its menu has Stop, Resume rows for earlier tasks, Today and Open Ariadne. Stop from the menu: within half a minute the bar shows a stopwatch.
C23. Leave nothing running inside the nudge hours: after 15 minutes the bar reads "15m unclaimed" in grey, at 30 yellow with a Tink, at 45 orange with a notification, at 60 red. "Claim …" in the menu opens Ariadne.
C10. Terminal: `ariadne import-tally "<path to tally.db>"` reports how many transitions it read and linked; run again, the journal size does not change. `ariadne clock` prints what is running.

## Budgets, retagging, display on

B1. Type `budget week #work 10h` (an area you log time on): one row "Budget #work: 10:00 a week" with what is logged so far. ↩: the list of budgets follows with "h:mm of 10:00 this week · N%". `~/ariadne/budgets.edn` has one line.
B2. `budget` alone lists them. ↩ on one opens its menu: Change its length… puts its line back; change the length, ↩: it replaces. Remove it removes it and returns to the list. Type `bu`: a `budget` row is offered, and ⇥ completes it. `budget week #work 0`, ↩ removes it. `budget review for the board` shows a row saying a length is missing, and can still be captured as an item.
B3. Set a day, a week and a month budget, then open `glance`: a "Budgets" section above the timeline with a meter each, in the area's colour, ticked when met. `week` shows the week and month ones, `month` the month ones. Step back with ⌥↑: the meters show that day's or week's time.
B3a. **Work and other:** with time logged today on `#work` and on something else, open `glance`: under the total a bar headed "Work and other" has two parts as wide as their time, work in `#work`'s colour and the rest in grey, with "Work h:mm N%" and "Other h:mm N%" under it. `week` and `month` have the same bar for their window; `glance #home` shows it all as Other. `board` and `timeline` lead with two such bars, Today and This week. Set **Work areas** to `#home`: the parts swap. Does the bar read well on your theme, in the board's blue too?
B4. `time`, ↩, type `today`, then ⌘⇧↩: the line empties and the row explains retagging. Type `#test`: "Retag N blocks: +#test", with a note on blocks that belong to items. ↩: back in the time view the free lines carry `#test`. `undo` in the list takes it back. Retag with `-#test` works the same.
B5. Stop the clock, lock the screen for 20 minutes, unlock, wait a little, then type some words: between "Start the clock: … from now" and "… since HH:MM · the whole gap" there is a row "since the display came on". The first time it may take a second: `pmset -g log` is slow. If the row never appears, run `pmset -g log | grep 'Display is turned on' | tail -3` in a terminal and tell me what the lines look like.
B6. **Daybook**, only with daybook installed and its daemon running: set **Daybook program** to its path, such as `~/.cargo/bin/daybook`. Stop the clock, work in two or three applications for 20 minutes, then `ari`: under "Unclaimed …" a row with an eye reads like `Mail 8, Zed ariadne` and its note says what daybook saw. ↩ puts it in the line and the row becomes "Claim since HH:MM"; change a name, ↩ claims it, and `undo` takes it back. `timeline day`: a strip named "observed" under the dates shows the same stretches; pointing at one names its window. With the setting empty neither the row nor the strip is there. If the row never appears, run `~/.cargo/bin/daybook segments --from <today>T00:00 --to <today>T23:59` in a terminal and tell me what it prints.
B7. **Reviewing what daybook saw**, with B6 set up: `observed` ↩ lists today's stretches, newest first, each "unlogged", "partly logged" or "on …". Type a word of an application: the list narrows. ↩ on a stretch, type a word of a task, ↩: the list comes back, the notice says "Logged HH:MM–HH:MM … on …", and the stretch reads "on" that task. `time` shows a block for it. Back in `observed`, another stretch of the same application now reads "as last time: …"; ↩ ↩ logs it. Narrow to an application, ⌘⇧↩, ↩ on a task: every stretch listed is logged. ↩ on a stretch, type `Try the review #inbox`, ↩ on "New task": the task exists and holds the time. `undo` ↩ after each takes it back. If ⌘⇧↩ does nothing in this view, tell me which key you have set for "all".

## Reminders

R1. Type `+2 tea`: one row, "Remind HH:MM: tea", saying "in 2 min · in big letters then". ↩: "Reminder set for HH:MM: tea". macOS may ask whether osascript may control Alfred. Two minutes later, on the minute, `tea` fills the screen in Large Type and a notification stays behind. `~/ariadne/reminders.edn` held one line until then and is empty after.
R2. Type `+30s blink`, ↩: it shows half a minute later, to the second.
R3. Type `21:00 stand up` (any time still ahead today), ↩. With nothing typed, the list shows "⏰ stand up" under the running task, with the time and how long until then. A time already past (`9:00 standup` in the afternoon) says "tomorrow 09:00".
R4. Type `21:00` alone: the row asks for the text and ↩ does nothing. `daily standup` (no time) is still offered as a new item, and `mail 23:59` says the time has not happened and that a time first makes a reminder.
R5. Type `daily 9:00 standup`, ↩, then `every 45m drink water until 18:00`, ↩. Type `reminders`: all waiting, next first; repeats carry a repeat symbol and say "next …". `rem water` narrows to one. `remi` offers a row that completes the word.
R6. ↩ on the standup row: Edit…, Skip the next one, Stop it, Show it now. "Show it now" puts `standup` in Large Type at once and nothing else changes. "Skip the next one": the row now says "that one is skipped". ⌃[ goes back to the `reminders` list.
R7. ↩ on a reminder, Edit…: the line holds what you typed. Change the time; the row says "Replace with …"; ↩ replaces it, and `ls ~/Library/LaunchAgents | grep ariadne.remind` shows one agent per reminder waiting, with a new id for the replaced one.
R8. On a one-shot: Cancel it. On `rem water` press ⌘⇧↩: "Stop this reminder"; ↩ stops it, and its agent is gone from LaunchAgents.
R9. Set two reminders with the same text (`+50 tea`, `+55 tea`): the menu of either offers "Stop all 2 with this text".
R10. With the SwiftBar plugin installed (run `bar` again after this update): the menu has "Reminders · N" with a submenu; choosing an entry opens Ariadne on `reminders <its text>`.
R11. Alfred: `ari +1 quick check` ↩ answers "Reminder set for …" without opening the panel. Terminal: `ariadne remind` lists what waits.
R12. `? rem` shows the help line on reminders above the list.

## Overview pane

33. Counts match the file: on today's list / done today, overdue / due within 3 days, open / projects / ideas, done in the last 7 days.
34. Under OPEN BY AREA, one line per area with a bar scaled to the busiest area and its open count, with "· N☀︎" where items are picked for today. That list takes no arrow keys and shows no selection.

## Data and edges

35. Open `items.edn`: one map per line. Add `:note "hand edit"` to an item and change another's `:today` to yesterday. Reopen the panel: the second item leads the suggestions with "carried over from …". After any action the `:note` is still in the file.
35a. **Demo:** `demo` ↩ ↩: the bottom left says "Demo data · 40 items and 5 weeks of time…", the list leads with "▶ Fix the parser error messages", ends with a `demo` row and has "Demo data" at the bottom right. `glance month`, `board`, `timeline` and `stats` all have something to draw, and the menu bar shows the demo's task. `demo` ↩: "Leave the demo" is first and says when the demo was made; ↩ and your own list is back, with `items.edn` as it was. Things to judge by eye: the masks icon of the rows, and whether the month's calendar looks like a month someone lived.
36. Remove the closing `]` from `items.edn` and reopen: a red line names the file and nothing is overwritten. Restore it.
37a. → on a row opens its menu and → on an entry does it; ← steps back, also with words typed in the line, and does nothing in the list. `^project`, →, Board of its tasks, →, then ←: the project's menu is back; ← again: the list.
37. ⌃[ in the search closes the panel; in a menu it only goes back. ⎋ closes the panel in both. In a project's menu, Its tasks…, then ⌃[: the project's menu is back. A project's menu lists Stats, Board, Timeline, Glance and Time of its tasks, and ↩ on one opens that view for the project.
38. Terminal: `cd rust && cargo test` passes; `cargo run -- list "#home"` prints the same items as step 16.
