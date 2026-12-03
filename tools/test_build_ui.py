import json
import subprocess
import sys
from pathlib import Path

import pytest

BUILDER = Path(__file__).with_name("build_ui.py")
SPOT = ["{value:query.text}", "{value:items.selected.uid}", "{var:view}", "{var:back}"]


@pytest.fixture(scope="module")
def bundle(tmp_path_factory):
    built = tmp_path_factory.mktemp("bundle")
    subprocess.run([sys.executable, str(BUILDER), str(built)], check=True)
    return built


def read(bundle, path):
    return json.loads((bundle / path).read_text())


def shortcuts(bundle):
    root = read(bundle, "ui.json")["window"]["root"]
    return {entry["shortcut"]: entry["action"] for entry in root["shortcuts"]}


def test_the_list_wraps_from_its_first_row_to_its_last(bundle):
    listing = read(bundle, "components/items.json")["components"][1]
    assert listing["behaviour"]["selection"]["wrap"] == "vertical", "↑ on the first row should reach the last rows"


@pytest.mark.parametrize(
    ("key", "verb"),
    [
        ("⌘↩", "capture"),
        ("⌥↩", "start-line"),
        ("⌘D", "done"),
        ("⌘T", "today"),
        ("⌘E", "edit"),
    ],
)
def test_a_key_acts_without_a_menu(bundle, key, verb):
    working, script = shortcuts(bundle)[key]
    assert working["src"]["update"]["ids"]["notice"]["text"] == "Working…", f"{key} should say it is working first"
    assert script["args"] == ["ui", verb, *SPOT], f"{key} should run {verb} with the line, the row, the view and the way back"
    assert script["async"] is True, f"{key} should not block the panel"


@pytest.mark.parametrize(("key", "name"), [("\t", "the tab character"), ("⇥", "the tab glyph"), ("⌃I", "⌃I")])
def test_tab_extends_the_line_under_every_spelling_of_the_key(bundle, key, name):
    assert shortcuts(bundle).get(key, {}).get("args") == ["ui", "tab", *SPOT], f"{name} should run tab with the line, the row, the view and the way back"
