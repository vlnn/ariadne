import json
import plistlib
from pathlib import Path

import pytest

PLIST = plistlib.loads(Path(__file__).parent.with_name("info.plist").read_bytes())
OBJECTS = {made["uid"]: made for made in PLIST["objects"]}
HOTKEY, PANEL, VARIABLES = "alfred.workflow.trigger.hotkey", "alfred.workflow.userinterface.alfredui", "alfred.workflow.utility.argument"
WINDOW_CHOICE = "alfred.workflow.utility.json"


def next_of(uid):
    return [OBJECTS[link["destinationuid"]] for link in PLIST["connections"].get(uid, [])]


def reaches_the_panel_with(uid):
    variables = {}
    while OBJECTS[uid]["type"] != PANEL:
        (following,) = next_of(uid)
        if following["type"] == VARIABLES:
            variables.update(following["config"]["variables"])
        uid = following["uid"]
    return variables


def panel_hotkeys():
    hotkeys = [made["uid"] for made in PLIST["objects"] if made["type"] == HOTKEY]
    return [reaches_the_panel_with(uid) for uid in hotkeys if next_of(uid)[0]["type"] in (WINDOW_CHOICE, VARIABLES)]


@pytest.mark.parametrize(
    ("variables", "opens"),
    [
        ({}, "the list"),
        ({"scope": "{var:hotkey_filter}"}, "the list inside the second hotkey's filter"),
        ({"starts_in": "next"}, "next"),
    ],
)
def test_a_hotkey_opens_the_panel(variables, opens):
    assert variables in panel_hotkeys(), f"one hotkey should open {opens}"


def test_the_configuration_offers_every_key_the_panel_binds():
    panel = json.loads(Path(__file__).parent.with_name("ariadne.alfredui").joinpath("ui.json").read_text())
    bound = {name: made["default"] for name, made in panel["variablesconfig"].items() if name.startswith("key_")}
    fields = [field for field in PLIST["userconfigurationconfig"] if field["variable"].startswith("key_")]
    offered = {field["variable"]: field["config"]["default"] for field in fields}
    assert offered == bound and len(bound) == 9, "each key should be a field of the configuration, with the default the panel falls back to"
    assert all(field["config"]["required"] for field in fields), "a key's field should not be left empty: the hints would name a key the panel does not bind"


def test_every_object_has_a_place_on_the_canvas():
    assert set(PLIST["uidata"]) == set(OBJECTS), "Alfred stacks objects without a position in the corner"


def test_the_readme_alfred_shows_counts_the_hotkeys():
    assert "Give the four hotkeys a key" in PLIST["readme"], "the import sheet should say how many hotkeys need a key"


def ways_into(uid):
    return [OBJECTS[source] for source, links in PLIST["connections"].items() if any(link["destinationuid"] == uid for link in links)]


def test_every_way_to_the_panel_passes_the_choice_of_window():
    (panel,) = [made for made in PLIST["objects"] if made["type"] == PANEL]
    (choice,) = ways_into(panel["uid"])
    asked = json.loads(choice["config"]["json"])["alfredworkflow"]
    assert choice["type"] == WINDOW_CHOICE and asked == {"arg": "{query}", "config": {"launchmode": "{var:own_window}"}}, "the panel should open inside Alfred or in a window of its own as the setting says, with its argument passed on"
    assert len(ways_into(choice["uid"])) == 5, "the keyword, the panel's three hotkeys and the external trigger should all pass the choice"


def test_the_window_of_its_own_is_a_setting_that_is_off_until_asked_for():
    (field,) = [field for field in PLIST["userconfigurationconfig"] if field["variable"] == "own_window"]
    assert (field["type"], field["config"]["default"]) == ("checkbox", False), "the panel should stay inside Alfred unless the box is ticked"


def test_a_window_of_its_own_remembers_its_size():
    window = json.loads(Path(__file__).parent.with_name("ariadne.alfredui").joinpath("ui.json").read_text())["window"]
    assert window["frameautosave"] is True and window.get("resizeable", True), "a window dragged to a size should open at that size again"
