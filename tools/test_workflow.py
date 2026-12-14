import plistlib
from pathlib import Path

import pytest

PLIST = plistlib.loads(Path(__file__).parent.with_name("info.plist").read_bytes())
OBJECTS = {made["uid"]: made for made in PLIST["objects"]}
HOTKEY, PANEL, VARIABLES = "alfred.workflow.trigger.hotkey", "alfred.workflow.userinterface.alfredui", "alfred.workflow.utility.argument"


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
    return [reaches_the_panel_with(uid) for uid in hotkeys if next_of(uid)[0]["type"] in (PANEL, VARIABLES)]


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


def test_every_object_has_a_place_on_the_canvas():
    assert set(PLIST["uidata"]) == set(OBJECTS), "Alfred stacks objects without a position in the corner"


def test_the_readme_alfred_shows_counts_the_hotkeys():
    assert "Give the four hotkeys a key" in PLIST["readme"], "the import sheet should say how many hotkeys need a key"
