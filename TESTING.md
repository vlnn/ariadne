# First-session test

Run in order; each step sets up the next. About ten minutes. `cargo test` in `rust/` covers the helper and the wrapper script; this list covers what only Alfred can show.

## Setup

1. **Import** `Areas-0.3.2.alfredworkflow` over the old one. The configuration keeps your data folder.
2. **First launch:** `areas` ↩. The panel opens inside Alfred with "Loading…" in the list. About a minute later the list and the right pane fill in.
   - Typing while it compiles shows "Compiling the helper…" and must not freeze Alfred.
   - A red line at the bottom means the build or the helper failed; it names the log or the command to run by hand.
3. **Reopen:** ⎋, then `areas` ↩. The list should be there at once.

## Search

4. **Default list:** with nothing typed, today's open picks come first, then suggestions with their reason ("carried over from …", "due in 2 d", "oldest in #home"). The bottom right says "N found · Today and suggested".
5. **Filtering:** each keystroke narrows the list.
   - `#home` shows open items in that area; `#home #work` shows either.
   - `#w` shows items of every area starting with w (`#work`, `#week`, …); a ⇧↩ export of that list has one section per such area.
   - `!idea` and `!project` show only that kind.
   - `+all` shows every open item, `+today` today's picks including finished ones, `+sug` suggestions only, `+done` finished items newest first.
   - `zzz +all` shows "Nothing here".
6. **Selection:** ↑ ↓ move through the list while the cursor stays in the search line. The top of the right pane follows: text, areas, due date, status, and the keys for that row.
7. **Launch with a filter:** close, then `areas #home` ↩. The line is pre-filled and the list filtered.

## Capture

8. Type `Try the panel #test due:+2 !today`. The last row reads "Capture: Try the panel" with "new task in #test · due … · on today's list".
9. ↓ to that row, ↩. The line clears, the bottom left says "Captured task “Try the panel” in #test", and `#test` appears among the areas on the right.
10. `cap Loose thought` ↩ from Alfred's normal line posts a notification; `areas #inbox` then shows it.

## Item menu (↩)

11. `areas`, type `try`, ↩ on the item. The list becomes its actions: Take off today's list, Mark done, Drop, Copy its text, Everything listed…. The line is empty and the bottom right says "Actions for: Try the panel".
12. Type `dr`: only Drop remains. ⎋: back to the search with `try` in the line again.
13. ↩ ↩ (the first entry): bottom left says "Off today's list: Try the panel", and the row loses "today".
14. ↩, ↓, ↩ (Mark done): the item leaves the open list. `+done` shows it first; its menu starts with Reopen. Reopen it.
15. ↩, Copy its text, then paste somewhere: the item's text.

## Menu for everything listed (⇧↩)

16. Type `#home`, ⇧↩. Entries carry counts: "Put on today's list: N items", "Mark done: N items", "Drop: N items", then PDF, Markdown and Org. If ⇧↩ opens one item's menu, try ⌘⇧↩ and note it.
17. ↩ on "Put on today's list". Bottom left reports the count; every `#home` row shows "today"; the right pane's "on today's list" number and the `#home` line follow.
18. ⇧↩, "Take off today's list": back to before.
19. ⇧↩, "PDF overview for the tablet": a PDF opens with only the `home` section, a box per task, a triangle per project, a dash per idea. It is in `<data folder>/export/`.
20. ⇧↩, Markdown, then Org: each opens a file of the same items.
21. With "PDF send command" set in the configuration, the PDF entry runs it and the bottom left says "Sent …" without opening the file.

## Overview pane

22. Counts match the file: on today's list / done today, overdue / due within 3 days, open / projects / ideas, done in the last 7 days.
23. One line per area with a bar scaled to the busiest area, its open count, and "N today" where items are picked. The area list takes no arrow keys and shows no selection.

## Data and edges

24. Open `items.edn`: one map per line. Add `:note "hand edit"` to an item and change another's `:today` to yesterday. Reopen the panel: the second item leads the suggestions with "carried over from …". After any action the `:note` is still in the file.
25. Remove the closing `]` from `items.edn` and reopen: a red line names the file and nothing is overwritten. Restore it.
26. ⎋ in the search closes the panel; in a menu it only goes back.
27. Terminal: `cd rust && cargo test` passes; `cargo run -- list "#home"` prints the same items as step 16.
