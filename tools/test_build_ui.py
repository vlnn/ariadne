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


KEYS = {"capture": "⌘↩", "start": "⌥↩", "all": "⌘⇧↩", "done": "⌘D", "today": "⌘T", "edit": "⌘E", "drop": "⌘K", "back": "⌘.", "close": "⌘W"}


def set_key(name):
    return "{var:key_%s}" % name


@pytest.mark.parametrize(("name", "default"), KEYS.items())
def test_a_key_is_a_setting_with_a_default(bundle, name, default):
    settings = read(bundle, "ui.json")["variablesconfig"]
    assert settings[f"key_{name}"] == {"src": "variable", "scriptenv": True, "default": default}, f"key_{name} should come from the configuration, reach the helper and default to {default}"
    assert set_key(name) in shortcuts(bundle), f"a shortcut should be bound to whatever key_{name} holds"


def test_no_key_that_can_be_set_is_written_into_the_panel(bundle):
    written = [key for key in shortcuts(bundle) if "⌘" in key or key == "⌥↩"]
    assert written == [], "every ⌘ key and ⌥↩ should be bound through its setting"


@pytest.mark.parametrize(
    ("name", "verb"),
    [
        ("capture", "capture"),
        ("start", "start-line"),
        ("done", "done"),
        ("today", "today"),
        ("edit", "edit"),
        ("drop", "drop"),
    ],
)
def test_a_key_acts_without_a_menu(bundle, name, verb):
    key = set_key(name)
    working, script = shortcuts(bundle)[key]
    assert working["src"]["update"]["ids"]["notice"]["text"] == "Working…", f"{key} should say it is working first"
    assert script["args"] == ["ui", verb, *SPOT], f"{key} should run {verb} with the line, the row, the view and the way back"
    assert script["async"] is True, f"{key} should not block the panel"



def test_the_helper_is_told_which_view_a_hotkey_opens(bundle):
    settings = read(bundle, "ui.json")["variablesconfig"]
    assert settings["starts_in"] == {"src": "variable", "scriptenv": True, "default": ""}, "starts_in should reach the helper, and be empty for the other ways in"


def header_parts(bundle):
    line = read(bundle, "components/header.json")["components"][1]
    return {part["id"]: part for part in line["components"]}, line


def test_the_line_is_a_text_area_so_tab_reaches_it(bundle):
    parts, _ = header_parts(bundle)
    query = parts["query"]
    assert query["type"] == "textarea", "a text field gives ⇥ to the focus ring; a text area takes it as a character"
    assert query["focus"] is True, "the line should have the keyboard when the panel opens"
    assert query["events"] == [{"triggers": ["changed"], "action": "{file:actions/typed.json}"}], "every edit, a tab included, should reach the helper"


def test_the_hint_lies_behind_the_line(bundle):
    parts, line = header_parts(bundle)
    assert (line["layout"], list(parts)) == ("stack", ["hint", "query"]), "the hint should be drawn first, under the line"
    assert parts["query"]["background"] == "#00000000", "the line should be see-through so the hint shows"
    assert parts["hint"]["font"] == parts["query"]["font"], "the hint should be set like the line it stands in for"


def test_return_is_left_to_the_line(bundle):
    assert "↩" not in shortcuts(bundle), "a text area types ↩ as a line break, which the helper takes as ↩: a shortcut too would enter twice"


def test_the_menu_for_everything_opens_with_a_key_of_its_own(bundle):
    keys = shortcuts(bundle)
    assert keys[set_key("all")] == "{file:actions/all.json}", "the key set for everything should open the menu for everything listed"
    assert "⇧↩" not in keys, "a text area types ⇧↩ as a line break, so it cannot be a key of its own"


def test_control_i_still_extends_the_line(bundle):
    assert shortcuts(bundle)["⌃I"]["args"] == ["ui", "tab", *SPOT], "⌃I should run tab with the line, the row, the view and the way back"



def test_the_back_and_close_keys_do_what_escape_and_the_panel_do(bundle):
    keys = shortcuts(bundle)
    assert keys[set_key("back")] == keys["⌃["], "the key set for back should step back like ⌃["
    assert keys[set_key("close")] == {"type": "json", "src": {"finish": {}}}, "the key set for close should close the panel"


def test_the_arrows_step_back_and_enter(bundle):
    keys = shortcuts(bundle)
    assert keys["←"] == {"type": "script", "src": "scripts/ariadne", "args": ["ui", "arrow-back", "{var:view}", "{var:back}", "{value:query.text}"], "async": True}, "← should step back with the view, the way back and the line"
    assert keys["→"] == "{file:actions/enter.json}", "→ should enter like ↩"


def test_the_canvas_tells_the_helper_where_its_page_went(bundle):
    canvas = read(bundle, "components/items.json")["components"][0]
    expected = {"type": "script", "src": "scripts/ariadne", "args": ["ui", "moved", "{value:canvas.src}", "{value:query.text}", "{var:view}", "{var:dropped}"], "async": True}
    assert canvas["events"] == [{"triggers": ["changed"], "action": expected}], "a page the canvas goes to should reach the helper, with the line, the view and the last drop"
    assert read(bundle, "ui.json")["variablesconfig"]["dropped"] == {"default": ""}, "the last drop acted on should be a variable the panel keeps"
