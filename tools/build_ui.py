import json
import sys
from pathlib import Path

BUNDLE = Path(sys.argv[1])
SPOT = ["{value:query.text}", "{value:items.selected.uid}", "{var:view}", "{var:back}"]
WORKING = {"type": "json", "src": {"update": {"ids": {"notice": {"text": "Working…", "colour": "secondaryLabelColor"}}}}}
ACROSS = {"position": "centre", "stretch": "horizontal"}
SELECTED_BACKGROUND, SELECTED_TEXT = "alfredSelectedResultBackgroundColor", "alfredSelectedResultTextColor"
SETTING = {"src": "variable", "scriptenv": True}
# the keys the configuration can set, with the defaults the panel falls back to
KEYS = {"capture": "⌘↩", "start": "⌥↩", "all": "⌘⇧↩", "done": "⌘D", "today": "⌘T", "edit": "⌘E", "drop": "⌘K", "back": "⌘.", "close": "⌘W"}


def key(name):
    return "{var:key_%s}" % name


LINE_KEYS = {key("capture"): "capture", key("start"): "start-line"}
ITEM_KEYS = {key(name): name for name in ("done", "today", "edit", "drop")}


def dump(path, value):
    target = BUNDLE / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def script(verb, args=SPOT, **keys):
    return {"type": "script", "src": "scripts/ariadne", "args": ["ui", verb, *args], **keys}


def detail_line(ident, height, colour, font):
    constraints = {**ACROSS, "size": {"height": height}}
    return {"constraints": constraints, "id": ident, "type": "label", "text": "", "colour": colour, "font": font, "linebreak": "wordwrap"}


def heading(text):
    constraints = {**ACROSS, "insets": {"top": 8}}
    return {"constraints": constraints, "type": "label", "text": text, "colour": "tertiaryLabelColor", "font": {"size": 10, "weight": "semibold"}}


def count_line(ident):
    font = {"size": 11, "monospaced": "digits"}
    return {"constraints": ACROSS, "id": ident, "type": "label", "text": "", "colour": "secondaryLabelColor", "font": font, "linebreak": "truncatetail"}


def actions():
    dump("actions/enter.json", [WORKING, script("enter", **{"async": True})])
    dump("actions/all.json", script("all"))
    dump("actions/typed.json", script("typed"))
    shown = {"s_title": "d_title", "s_meta": "d_meta", "s_keys": "d_keys"}
    dump("actions/show-selected.json", {
        "type": "json",
        "variables": {name: "{value:self.selected.%s}" % key for name, key in shown.items()},
        "src": {"update": {"ids": {key: {"text": "{var:%s}" % name} for name, key in shown.items()}}},
    })


def header():
    font = {"size": 22, "weight": "light"}
    hint = {
        "id": "hint", "type": "label", "colour": "tertiaryLabelColor", "font": font, "linebreak": "truncatetail",
        "text": "Search · #area ^project !idea +today +all +done · ? for help · or type a new item",
    }
    # a text field hands ⇥ to the focus ring; a text area takes it as a character, which reaches the helper as an edit
    field = {
        "constraints": {"size": {"height": 30}},
        "id": "query", "type": "textarea", "text": "", "focus": True, "background": "#00000000", "font": font,
        "textinsets": {"horizontal": 0, "vertical": 0}, "disableallsubstitutions": True, "behaviour": {"mode": "replace", "scroll": "end"},
        "accessibility": {"label": "Search", "help": "Type words to filter the items, or a new item to capture."},
        "events": [{"triggers": ["changed"], "action": "{file:actions/typed.json}"}],
    }
    line = {"constraints": {"region": "centre", "position": "centre", "stretch": "horizontal"}, "type": "view", "layout": "stack", "components": [hint, field]}
    glyph = {
        "constraints": {"region": "left", "position": "centre", "size": {"width": 24, "height": 24}},
        "type": "imageview", "contenttintcolour": "secondaryLabelColor",
        "image": {"type": "symbol", "src": "square.grid.2x2", "size": {"width": 22}},
        "accessibility": {"label": "Ariadne"},
    }
    scope = {
        "constraints": {"region": "right", "position": "centre"},
        "id": "scope", "type": "label", "text": "{var:scope}", "colour": "secondaryLabelColor", "font": {"size": 15, "weight": "medium"},
        "accessibility": {"label": "Filter the panel was opened with"},
    }
    dump("components/header.json", {"constraints": {"region": "top"}, "type": "view", "layout": "border", "padding": 12, "spacing": 10, "components": [glyph, line, scope]})


def items():
    clicked = script("enter", ["{value:query.text}", "{data:uid}", "{var:view}", "{var:back}"], **{"async": True})
    texts = {
        "constraints": {"region": "centre", "position": "left", "stretch": "horizontal"},
        "type": "view", "layout": "inline", "direction": "vertical", "spacing": 1,
        "components": [
            {"constraints": ACROSS, "id": "title", "type": "label", "linebreak": "truncatetail", "font": {"size": 14}},
            {"constraints": ACROSS, "id": "meta", "type": "label", "linebreak": "truncatetail", "font": {"size": 11}},
        ],
    }
    mark = {"constraints": {"region": "left", "position": "centre", "size": {"width": 18, "height": 18}}, "id": "mark", "type": "imageview", "resize": "fit"}
    cell = {
        "height": 46,
        "init": {"itemrow.background": None, "title.colour": "labelColor", "meta.colour": "secondaryLabelColor", "mark.contenttintcolour": "secondaryLabelColor"},
        "selected": {"itemrow.background": SELECTED_BACKGROUND, "title.colour": SELECTED_TEXT, "meta.colour": SELECTED_TEXT, "mark.contenttintcolour": SELECTED_TEXT},
        "root": {
            "id": "itemrow", "type": "view", "layout": "border", "padding": 6, "spacing": 10, "cornerradius": 7,
            "events": [{"triggers": ["doubleclicked"], "action": [WORKING, clicked]}],
            "components": [mark, texts],
        },
    }
    listing = {
        "id": "items", "type": "dataview", "padding": 6, "placeholder": "Loading…",
        "behaviour": {"selection": {"wrap": "vertical"}}, "data": {"type": "basic", "src": []},
        "events": [{"triggers": ["changed"], "action": "{file:actions/show-selected.json}"}],
        "cell": cell,
    }
    # a page has one way to tell the helper anything: going to another address, which the helper reads for a drop on the board
    went = script("moved", ["{value:canvas.src}", "{value:query.text}", "{var:view}", "{var:dropped}"], **{"async": True})
    canvas = {"id": "canvas", "type": "webkitview", "text": "", "opacity": 0.0, "openlinksexternally": False,
              "events": [{"triggers": ["changed"], "action": went}],
              "accessibility": {"label": "Board, timeline or help article"}}
    dump("components/items.json", {"constraints": {"region": "centre"}, "type": "view", "layout": "stack", "components": [canvas, listing]})


def area_cell():
    name = {"constraints": {"region": "left", "position": "left", "size": {"width": 112}}, "id": "aname", "type": "label", "font": {"size": 11}, "linebreak": "truncatetail"}
    bar = {"constraints": {"region": "centre", "position": "centre", "stretch": "horizontal"}, "id": "abar", "type": "progress", "thickness": 4}
    count = {"constraints": {"region": "right", "position": "right", "size": {"width": 58}}, "id": "acount", "type": "label", "textalign": "right",
             "colour": "secondaryLabelColor", "font": {"size": 11, "monospaced": "digits"}}
    return {
        "height": 22,
        "init": {"aname.colour": "labelColor", "abar.opacity": 1.0, "abar.progress": 0.0},
        "root": {"id": "arearow", "type": "view", "layout": "border", "padding": 3, "spacing": 8, "components": [name, bar, count]},
    }


def side():
    summary = {
        "constraints": {"region": "top"}, "type": "view", "layout": "inline", "direction": "vertical", "padding": 14, "spacing": 4,
        "components": [
            detail_line("d_title", 40, "labelColor", {"size": 14, "weight": "semibold"}),
            detail_line("d_meta", 44, "secondaryLabelColor", {"size": 11}),
            detail_line("d_keys", 46, "tertiaryLabelColor", {"size": 11}),
            heading("OVERVIEW"),
            count_line("o_clock"), count_line("o_today"), count_line("o_due"), count_line("o_open"), count_line("o_week"),
        ],
    }
    areas = {
        "constraints": {"region": "centre"}, "id": "areastats", "type": "dataview", "padding": 8, "placeholder": "Nothing to count yet",
        "behaviour": {"selection": {"allowempty": True}}, "data": {"type": "basic", "src": []}, "cell": area_cell(),
    }
    dump("components/side.json", {
        "constraints": {"region": "right", "size": {"width": 300}}, "type": "view", "layout": "border",
        "background": {"light": "#0000000a", "dark": "#ffffff0d"}, "components": [summary, areas],
    })


def footer():
    notice = {"constraints": {"region": "centre", "position": "left", "stretch": "horizontal"}, "id": "notice", "type": "label", "text": "", "colour": "labelColor", "linebreak": "truncatemiddle", "font": {"size": 11}}
    status = {"constraints": {"region": "right", "position": "right"}, "id": "status", "type": "label", "text": "", "textalign": "right", "colour": "secondaryLabelColor", "linebreak": "truncatetail", "font": {"size": 11, "monospaced": "digits"}}
    dump("components/footer.json", {"constraints": {"region": "bottom"}, "type": "view", "layout": "border", "padding": 8, "spacing": 12, "components": [notice, status]})


def window():
    back = script("leave", ["{var:view}", "{var:back}", "{value:query.text}"], **{"async": True})
    root = {
        "type": "view", "layout": "border",
        "events": [
            {"triggers": ["preload"], "action": script("start", ["{var:typed}"], **{"async": True})},
            {"triggers": ["launched"], "action": script("opened", ["{var:typed}"], **{"async": True})},
        ],
        "shortcuts": [
            {"shortcut": "↑", "action": {"type": "function", "src": "items", "args": "selectprevious"}},
            {"shortcut": "↓", "action": {"type": "function", "src": "items", "args": "selectnext"}},
            {"shortcut": key("all"), "action": "{file:actions/all.json}"},
            {"shortcut": "⌃I", "action": script("tab")},
            *({"shortcut": pressed, "action": [WORKING, script(verb, **{"async": True})]} for pressed, verb in {**LINE_KEYS, **ITEM_KEYS}.items()),
            *({"shortcut": pressed, "action": back} for pressed in ("⎋", "⌃[", key("back"))),
            {"shortcut": "←", "action": script("arrow-back", ["{var:view}", "{var:back}", "{value:query.text}"], **{"async": True})},
            {"shortcut": "→", "action": "{file:actions/enter.json}"},
            {"shortcut": key("close"), "action": {"type": "json", "src": {"finish": {}}}},
            *({"shortcut": pressed, "action": script("earlier", **{"async": True})} for pressed in ("⌥↑", "⌃,")),
            *({"shortcut": pressed, "action": script("later", **{"async": True})} for pressed in ("⌥↓", "⌃.")),
        ],
        "components": ["{file:components/%s.json}" % part for part in ("header", "items", "side", "footer")],
    }
    dump("ui.json", {
        "bundleid": "me.vlnn.ariadne.ui",
        "log": {"level": "warning", "internal": True},
        "pulse": {"src": "scripts/ariadne", "args": ["ui", "tick", "{var:view}", "{var:drawn}", "{var:line}", "{var:asked}"], "interval": 30, "intervalmode": "delay"},
        "variablesconfig": {
            "typed": {"src": "args[0]", "default": ""}, "view": {"default": ""}, "back": {"default": ""}, "line": {"default": ""}, "drawn": {"default": ""}, "asked": {"default": ""}, "dropped": {"default": ""}, "draft_back": {"default": ""}, "scope": {**SETTING, "default": ""}, "starts_in": {**SETTING, "default": ""},
            "ariadne_dir": SETTING, "day_starts": SETTING, "tag_aliases": SETTING, "work_areas": SETTING, "nudge_every": SETTING, "nudge_hours": SETTING, "nudge_weekends": SETTING,
            "unclaimed_ladder": SETTING, "unclaimed_sounds": SETTING, "swiftbar_plugins": SETTING, "keyword": SETTING, "pdf_font": SETTING, "pdf_page": SETTING, "pdf_command": SETTING, "daybook_program": SETTING, "chat_url": SETTING, "chat_model": SETTING, "chat_key": SETTING,
            **{"key_%s" % name: {**SETTING, "default": default} for name, default in KEYS.items()},
        },
        "window": {"title": "Ariadne", "size": {"width": 900, "height": 780}, "minsize": {"width": 720, "height": 320}, "padding": 0, "root": root},
    })


for build in (actions, header, items, side, footer, window):
    build()
