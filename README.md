# Ariadne

The thread through the labyrinth: what there is to do, what you are doing, and where the time went.

## What

A task list and a time tracker in one Alfred 6 panel, over plain files you can edit by hand.

- **Items:** tasks, ideas and projects, tagged by area (`#home`, `#work`), picked for today, due on a date.
- **Clock:** time is logged by switching. Starting one thing ends the last, so there is no timer to forget.
- **Views:** a board, a timeline, stats, the glance, which draws where a day, week or month went, next, which lists what waits to be taken up, and observed, which lists what daybook saw, to log on tasks.
- **Around it:** budgets, reminders, nudges and a SwiftBar menu bar item.

## Why

To capture, find, plan and log time without leaving the keyboard or Alfred. The data stays in a few EDN files that you own, and nothing is stored twice: totals and running time are worked out from the journal whenever they are needed.

## When

Use it when you want one keyboard-driven place for both the to-do list and the time log. Ariadne replaces Areas, its earlier name, and tally's clock, whose history it can import. It is not for teams, sync or mobile.

## Where

- **Runs on:** macOS with Alfred 6 and the Powerpack. A release ships the helper and the timeline's window built for both Apple silicon and Intel. They are not signed with a Developer ID, so on install Ariadne takes macOS's quarantine mark off those two programs. `cargo` is needed only for a copy without them, or when macOS will not run the shipped helper: the helper then builds on first launch.
- **Install:** get `Ariadne-<version>.alfredworkflow` from the releases (or `make package`) and open it. Type `ari` ↩. Give the four hotkeys a key, since Alfred clears hotkeys on import.
- **Data:** `~/ariadne/` by default. You can change it under **Data folder** in the workflow configuration.
- **Help:** type `?` in the panel.
- **Try it first:** type `demo` ↩ for made-up data that shows every feature; `demo` ↩ again returns to your own.

## Docs

- [User manual](docs/manual.md): how to do things, chapter by chapter
- [Design and plans](docs/design.md): how it is built and where it is going
- [Manual test checklist](docs/testing.md): what only Alfred can show
