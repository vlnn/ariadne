(function () {
  var D = window.ARIADNE_TIMELINE, DAY = 1440, INBOX = 'inbox';
  var LABEL = 112, HEAD = 38, ROW = 24, BAR = 18, STRIP = 20, PAD = 8, LANE_MIN = 44, EDGE = 6, SETTLE = 350;
  var SCALES = ['hour', 'day', 'week', 'month', 'year'];
  var canvas = document.getElementById('tl-canvas'), ctx = canvas.getContext('2d'), info = document.getElementById('tl-info');
  var W = 0, H = 0, colours = {}, lanes = [], spans = [], hits = [], drag = null, hover = null, movedAt = 0, held = null, pending = 0;
  var today = dayOf(D.today), now = D.now;
  var state = { left: 0, ppm: 1, scale: 'month', scroll: 0, done: true, undated: false, sel: '', asked: '' };

  function dayOf(text) { var p = text.split('-'); return Date.UTC(+p[0], p[1] - 1, +p[2]) / 60000; }
  function date(m) { return new Date(m * 60000); }
  function iso(m) { return date(m).toISOString().slice(0, 10); }
  function fmt(m, options) { options.timeZone = 'UTC'; return date(m).toLocaleDateString('en-GB', options); }
  function clock(m) { return date(m).toISOString().slice(11, 16); }
  function hm(minutes) { return Math.floor(minutes / 60) + ':' + ('0' + Math.round(minutes % 60)).slice(-2); }
  function floorDay(m) { return Math.floor(m / DAY) * DAY; }

  function startOf(scale, m) {
    var d = date(m), day = floorDay(m);
    if (scale === 'hour') return Math.floor(m / 60) * 60;
    if (scale === 'week') return day - ((d.getUTCDay() + 6) % 7) * DAY;
    if (scale === 'month') return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), 1) / 60000;
    if (scale === 'year') return Date.UTC(d.getUTCFullYear(), 0, 1) / 60000;
    return day;
  }
  function nextOf(scale, start) {
    var d = date(start);
    if (scale === 'hour') return start + 60;
    if (scale === 'week') return start + 7 * DAY;
    if (scale === 'month') return Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + 1, 1) / 60000;
    if (scale === 'year') return Date.UTC(d.getUTCFullYear() + 1, 0, 1) / 60000;
    return start + DAY;
  }
  function titleOf(scale, start) {
    if (scale === 'hour') return fmt(start, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }) + ' · ' + clock(start) + '–' + clock(start + 60);
    if (scale === 'day') return fmt(start, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
    if (scale === 'week') return fmt(start, { day: 'numeric', month: 'short' }) + ' – ' + fmt(start + 6 * DAY, { day: 'numeric', month: 'short', year: 'numeric' });
    return fmt(start, scale === 'month' ? { month: 'long', year: 'numeric' } : { year: 'numeric' });
  }

  function stretchOf(item) {
    var begins = dayOf(item.begins), first = item.blocks.length ? floorDay(item.blocks[0][0]) : begins;
    if (item.status === 'done') {
      var end = item.done ? dayOf(item.done) : begins;
      return { from: Math.min(begins, first, end), to: end + DAY, state: 'done' };
    }
    if (!item.due) return { from: Math.min(begins, first, today), to: today + DAY, state: 'undated' };
    var due = dayOf(item.due), late = due < today;
    return { from: Math.min(begins, due), to: (late ? today : due) + DAY, state: late ? 'late' : 'open', due: due + DAY };
  }
  function shows(span) {
    if (span.state === 'done') return state.done;
    return span.state !== 'undated' || state.undated || span.item.blocks.length > 0;
  }
  function daysWorked(item) {
    var days = {};
    item.blocks.forEach(function (block) { var day = floorDay(block[0]); days[day] = (days[day] || 0) + block[1] - block[0]; });
    return days;
  }

  function build() {
    var names = D.areas.map(function (area) { return area.name; });
    if (D.items.some(function (item) { return !item.areas.length; }) && names.indexOf(INBOX) < 0) names.push(INBOX);
    var slot = {};
    D.areas.forEach(function (area) { slot[area.name] = area.slot; });
    lanes = (D.reminders.length ? [{ name: 'reminders', reminders: true, slot: 0, lines: [], minutes: 0 }] : []).concat(names.map(function (name) { return { name: name, slot: slot[name] || 0, lines: [], minutes: 0 }; }));
    var byName = {};
    lanes.forEach(function (lane, index) { lane.index = index; byName[lane.name] = lane; });
    spans = [];
    D.items.forEach(function (item) {
      item.minutes = item.blocks.reduce(function (sum, block) { return sum + block[1] - block[0]; }, 0);
      item.days = daysWorked(item);
      (item.areas.length ? item.areas : [INBOX]).forEach(function (area) {
        var span = stretchOf(item);
        span.item = item; span.lane = byName[area];
        span.lane.minutes += item.minutes;
        if (shows(span)) spans.push(span);
      });
    });
    D.lines.forEach(function (line) {
      (line.areas.length ? line.areas : [INBOX]).forEach(function (area) { if (byName[area]) { byName[area].lines.push(line); byName[area].minutes += line.at[1] - line.at[0]; } });
    });
    lanes.forEach(function (lane) { pack(spans.filter(function (span) { return span.lane === lane; }), lane); });
  }
  function pack(mine, lane) {
    var ends = [], last = [];
    mine.sort(function (a, b) { return a.from - b.from || a.to - b.to; });
    mine.forEach(function (span) {
      var row = 0;
      while (row < ends.length && ends[row] > span.from) row++;
      if (last[row]) last[row].room = span.from;
      ends[row] = Math.max(span.to, span.from + 4 * DAY); last[row] = span; span.row = row;
    });
    lane.rows = ends.length;
  }

  function look() { return JSON.stringify(state); }
  function remember() { try { window.name = 'ariadne-timeline:' + look(); } catch (e) {} }
  function recalled() {
    var texts = [D.look, (window.name || '').replace(/^ariadne-timeline:/, '')];
    for (var i = 0; i < texts.length; i++) { try { var seen = JSON.parse(texts[i]); if (seen && seen.ppm > 0) return seen; } catch (e) {} }
    return null;
  }
  function fit(start, end) { state.left = start; state.ppm = Math.max(1, W - LABEL) / (end - start); held = null; }
  function goTo(start) { fit(start, nextOf(state.scale, start)); changed(); }
  function period() { return startOf(state.scale, state.left + 0.5 / state.ppm + 0.01); }
  function span() { return (W - LABEL) / state.ppm; }
  function x(m) { return LABEL + (m - state.left) * state.ppm; }

  function settled() {
    var win = [state.left, state.left + span()], at = Date.now();
    if (held && at - movedAt < SETTLE) {
      win = [Math.min(held[0], win[0]), Math.max(held[1], win[1])];
      clearTimeout(pending); pending = setTimeout(draw, SETTLE - (at - movedAt) + 10);
    }
    held = win;
    return win;
  }
  function inView() {
    var win = settled(), whole = span() >= DAY - 1, clocked = {};
    lanes.forEach(function (lane) { lane.used = []; lane.active = false; });
    var touches = function (s, e) { return e > win[0] && s < win[1]; };
    spans.forEach(function (sp) {
      var worked = sp.item.blocks.some(function (block) { return touches(block[0], block[1]); });
      if (worked) { clocked[sp.item.id] = true; sp.lane.active = true; }
      sp.drawn = (whole || worked) && touches(sp.from, sp.to);
      if (sp.drawn) sp.lane.used[sp.row] = true;
    });
    lanes.forEach(function (lane) {
      if (lane.reminders) lane.active = D.reminders.some(function (r) { return r.at >= win[0] && r.at < win[1]; });
      else if (lane.lines.some(function (line) { return touches(line.at[0], line.at[1]); })) lane.active = true;
      var dense = 0;
      lane.dense = lane.used.map(function (used) { return used ? dense++ : -1; });
      lane.height = dense;
      lane.shown = lane.active || dense > 0;
    });
    var top = 0;
    lanes.forEach(function (lane) { lane.top = top; if (lane.shown) top += Math.max(LANE_MIN, STRIP + lane.height * ROW + PAD); });
    state.scroll = Math.max(0, Math.min(state.scroll, top - (H - HEAD)));
    return { whole: whole, total: top };
  }

  function readColours() {
    var style = getComputedStyle(document.body), names = ['ink', 'soft', 'line', 'paper', 'card', 'late', 'accent'];
    names.forEach(function (name) { colours[name] = style.getPropertyValue('--' + name).trim(); });
    colours.series = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(function (n) { return style.getPropertyValue('--s' + n).trim(); });
  }
  function fill(colour, alpha) { ctx.globalAlpha = alpha; ctx.fillStyle = colour; }
  function box(x0, y, w, h, colour, alpha) { fill(colour, alpha); ctx.fillRect(x0, y, w, h); ctx.globalAlpha = 1; }
  function text(label, x0, y, colour, font, max) {
    ctx.font = font || '12px -apple-system, sans-serif'; fill(colour, 1); ctx.textBaseline = 'middle';
    if (max !== undefined) { ctx.save(); ctx.beginPath(); ctx.rect(x0, y - 10, max, 20); ctx.clip(); ctx.fillText(label, x0, y); ctx.restore(); } else ctx.fillText(label, x0, y);
    return ctx.measureText(label).width;
  }
  function vline(at, strength) { box(Math.round(at), HEAD, 1, H - HEAD, colours.line, strength); }

  function grid(labels) {
    var dpx = state.ppm * DAY, first = floorDay(state.left) - DAY, last = state.left + span() + DAY;
    var context = dpx >= 400 ? 'day' : dpx >= 45 ? 'week' : dpx >= 6 ? 'month' : 'year', majors = [];
    for (var day = first; day <= last; day += DAY) {
      var d = date(day), dow = d.getUTCDay(), at = x(day);
      if (dpx >= 9 && dpx < 400 && (dow === 0 || dow === 6)) box(at, HEAD, dpx, H - HEAD, colours.line, 0.25);
      if (startOf(context, day) === day) majors.push(day);
      if (dpx >= 400) {
        var step = dpx >= 28800 ? 5 : dpx >= 7200 ? 15 : dpx >= 1800 ? 60 : 180;
        for (var minute = 0; minute < DAY; minute += step) {
          var mx = at + minute * state.ppm;
          if (mx < LABEL - 60 || mx > W) continue;
          vline(mx, minute === 0 ? 1 : 0.45);
          labels.push([mx + 4, clock(day + minute), false]);
        }
      } else if (dpx >= 45) { vline(at, dow === 1 ? 1 : 0.45); labels.push([at + 4, fmt(day, { weekday: 'short', day: 'numeric' }), false]); }
      else if (dpx >= 6) { if (dpx >= 18 || dow === 1) { vline(at, dow === 1 ? 1 : 0.45); labels.push([at + 3, String(d.getUTCDate()), false]); } }
      else if (d.getUTCDate() === 1) { vline(at, d.getUTCMonth() ? 0.45 : 1); if (dpx * 30 >= 26) labels.push([at + 3, fmt(day, { month: 'short' }), false]); }
    }
    var name = function (start) { return context === 'year' ? fmt(start, { year: 'numeric' }) : context === 'month' ? fmt(start, { month: 'long', year: 'numeric' }) : context === 'week' ? 'Week of ' + fmt(start, { day: 'numeric', month: 'short', year: 'numeric' }) : fmt(start, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }); };
    var heldStart = startOf(context, state.left);
    if (majors[0] !== heldStart) majors.unshift(heldStart);
    majors.forEach(function (start, i) {
      var pinned = Math.max(x(start) + 4, LABEL + 6), next = majors[i + 1] === undefined ? Infinity : x(majors[i + 1]);
      if (pinned < next - 150) labels.push([pinned, name(start), true]); else if (x(start) + 4 >= LABEL + 6) labels.push([x(start) + 4, name(start), true]);
    });
  }

  function laneY(lane) { return HEAD + lane.top - state.scroll; }
  function tracked(sp, x0, x1, y, colour) {
    var dpx = state.ppm * DAY, item = sp.item;
    ctx.save(); ctx.beginPath(); ctx.rect(Math.max(x0, LABEL), y, x1 - Math.max(x0, LABEL), BAR); ctx.clip();
    if (dpx < 200) Object.keys(item.days).forEach(function (day) { box(x(+day), y, Math.max(dpx, 1.5), BAR, colour, 0.4 + 0.35 * Math.min(1, item.days[day] / 240)); });
    else item.blocks.forEach(function (block) {
      var bx = x(block[0]), bw = Math.max(1.5, (block[1] - block[0]) * state.ppm);
      if (bx + bw < LABEL || bx > W) return;
      box(bx, y, bw, BAR, colour, 0.8);
      hits.push({ x0: bx, x1: bx + bw, y0: y, y1: y + BAR, span: sp, block: block });
    });
    ctx.restore();
  }
  function bar(sp, view) {
    var lane = sp.lane, row = lane.dense[sp.row], item = sp.item, colour = colours.series[lane.slot] || colours.soft;
    var from = sp.from, to = sp.to, due = sp.due;
    if (drag && drag.span === sp && drag.moved) { from = drag.from; to = drag.to; due = drag.due; }
    var x0 = x(from) + 1, x1 = Math.max(x(to) - 1, x0 + 4), y = laneY(lane) + STRIP + row * ROW + (ROW - BAR) / 2;
    var room = Math.max(x1, sp.room === undefined ? W : x(sp.room) - 6);
    if (room < LABEL || x0 > W || y + BAR < HEAD || y > H) return;
    var faded = sp.state === 'done', strong = sp.state === 'open' || sp.state === 'late';
    box(x0, y, x1 - x0, BAR, colour, faded ? 0.13 : sp.state === 'undated' ? 0.12 : 0.24);
    tracked(sp, x0, x1, y, colour);
    if (sp.state === 'late' && due !== undefined) box(Math.max(x(due), x0), y, x1 - Math.max(x(due), x0), BAR, colours.late, 0.35);
    ctx.globalAlpha = faded ? 0.4 : strong ? 1 : 0.5; ctx.strokeStyle = colour; ctx.lineWidth = 1; ctx.strokeRect(x0 + 0.5, y + 0.5, x1 - x0 - 1, BAR - 1); ctx.globalAlpha = 1;
    if (due !== undefined) box(x(due) - 2, y - 2, 2, BAR + 4, sp.state === 'late' ? colours.late : colours.ink, 1);
    if (state.sel === item.id) { ctx.strokeStyle = colours.accent; ctx.lineWidth = 2; ctx.strokeRect(x0 - 1, y - 1, x1 - x0 + 2, BAR + 2); }
    var tx = Math.min(Math.max(x0 + 6, LABEL + 6), Math.max(x0 + 6, x1 - 30));
    if (room - tx > 28) {
      var mark = item.running ? '▶ ' : item.picked ? '• ' : item.kind === 'idea' ? '✦ ' : '';
      var wide = text(mark + item.text, tx, y + BAR / 2, faded ? colours.soft : colours.ink, (item.kind === 'project' ? '600 ' : '') + '12px -apple-system, sans-serif', room - tx);
      if (faded) box(tx, y + BAR / 2, Math.min(wide, room - tx), 1, colours.soft, 0.9);
    }
    hits.push({ x0: x0, x1: Math.max(x1, Math.min(x0 + 60, room)), bar1: x1, y0: y, y1: y + BAR, span: sp, edges: view.whole && item.status === 'open' });
  }

  function strip(lane) {
    var dpx = state.ppm * DAY, y = laneY(lane), colour = colours.series[lane.slot] || colours.soft, win = [state.left, state.left + span()];
    if (dpx >= 200) return lane.lines.forEach(function (line) {
      var x0 = x(line.at[0]), x1 = Math.max(x(line.at[1]), x0 + 1.5);
      if (x1 < LABEL || x0 > W) return;
      box(x0, y + 3, x1 - x0, STRIP - 5, colour, 0.5);
      var tx = Math.max(x0 + 5, LABEL + 5);
      if (x1 - tx > 34) text(line.text, tx, y + 3 + (STRIP - 5) / 2, colours.ink, '11px -apple-system, sans-serif', x1 - tx - 3);
      hits.push({ x0: x0, x1: x1, y0: y + 3, y1: y + STRIP - 2, line: line });
    });
    var days = {};
    var add = function (s, e) { if (e > win[0] - DAY && s < win[1] + DAY) { var day = floorDay(s); days[day] = (days[day] || 0) + e - s; } };
    lane.lines.forEach(function (line) { add(line.at[0], line.at[1]); });
    spans.forEach(function (sp) { if (sp.lane === lane) sp.item.blocks.forEach(function (block) { add(block[0], block[1]); }); });
    Object.keys(days).forEach(function (day) {
      var tall = 2 + (dpx >= 45 ? 4 : 13) * Math.min(1, days[day] / 480);
      box(x(+day) + 0.5, y + STRIP - 3 - tall, Math.max(1, dpx - 1), tall, colour, dpx >= 45 ? 0.45 : 0.75);
      if (dpx >= 45) text(hm(days[day]) + ' logged', x(+day) + 5, y + 7, colours.soft, '10px -apple-system, sans-serif', dpx - 8);
    });
  }
  function reminders(lane) {
    var y = laneY(lane) + LANE_MIN / 2, shown = D.reminders.filter(function (r) { return x(r.at) >= LABEL - 8 && x(r.at) <= W; }).sort(function (a, b) { return a.at - b.at; });
    shown.forEach(function (r, i) {
      var at = x(r.at), room = i + 1 < shown.length ? x(shown[i + 1].at) - 10 : W;
      fill(colours.accent, 1); ctx.beginPath(); ctx.moveTo(at, y - 6); ctx.lineTo(at + 6, y); ctx.lineTo(at, y + 6); ctx.lineTo(at - 6, y); ctx.fill();
      if (room - at > 40) text((state.ppm * DAY >= 200 ? clock(r.at) + ' ' : '') + r.text, at + 10, y, colours.ink, undefined, room - at - 10);
      hits.push({ x0: at - 8, x1: at + 8, y0: y - 8, y1: y + 8, reminder: r });
    });
  }

  function dropPlace() {
    var lane = drag.lane, y = laneY(lane), tall = Math.max(LANE_MIN, STRIP + lane.height * ROW + PAD), sp = drag.span;
    box(LABEL, y, W - LABEL, tall, colours.accent, 0.14);
    var x0 = Math.max(x(sp.from) + 1, LABEL), x1 = Math.min(Math.max(x(sp.to) - 1, x0 + 4), W);
    ctx.setLineDash([4, 3]); ctx.strokeStyle = colours.accent; ctx.lineWidth = 1.5; ctx.strokeRect(x0, Math.min(Math.max(drag.y - BAR / 2, y + 2), y + tall - BAR - 2), x1 - x0, BAR); ctx.setLineDash([]);
  }
  function draw() {
    var ratio = window.devicePixelRatio || 1, frame = canvas.parentNode.getBoundingClientRect();
    W = Math.floor(frame.width); H = Math.floor(frame.height);
    if (canvas.width !== W * ratio || canvas.height !== H * ratio) { canvas.width = W * ratio; canvas.height = H * ratio; canvas.style.width = W + 'px'; canvas.style.height = H + 'px'; }
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    readColours();
    box(0, 0, W, H, colours.paper, 1);
    hits = [];
    var view = inView(), labels = [], shown = lanes.filter(function (lane) { return lane.shown; });
    ctx.save(); ctx.beginPath(); ctx.rect(LABEL, HEAD, W - LABEL, H - HEAD); ctx.clip();
    shown.forEach(function (lane, i) { if (i % 2 === 0) box(LABEL, laneY(lane), W - LABEL, Math.max(LANE_MIN, STRIP + lane.height * ROW + PAD), colours.card, 0.6); });
    grid(labels);
    shown.forEach(function (lane) { if (lane.reminders) reminders(lane); else strip(lane); });
    spans.forEach(function (sp) { if (sp.drawn && sp.lane.shown) bar(sp, view); });
    if (drag && drag.moved && drag.lane) dropPlace();
    box(x(now), HEAD, 1.5, H - HEAD, colours.accent, 1);
    ctx.restore();
    if (!shown.length) { ctx.textAlign = 'center'; text('Nothing in this stretch of time', (W + LABEL) / 2, (H + HEAD) / 2, colours.soft, '13px -apple-system, sans-serif'); ctx.textAlign = 'left'; }
    box(0, 0, W, HEAD, colours.paper, 1);
    ctx.save(); ctx.beginPath(); ctx.rect(LABEL, 0, W - LABEL, HEAD); ctx.clip();
    labels.forEach(function (label) { text(label[1], label[0], label[2] ? 11 : 28, label[2] ? colours.ink : colours.soft, (label[2] ? '600 12px' : '10px') + ' -apple-system, sans-serif'); });
    ctx.restore();
    box(0, HEAD, LABEL, H - HEAD, colours.paper, 1); box(LABEL, HEAD, 1, H - HEAD, colours.line, 1);
    ctx.save(); ctx.beginPath(); ctx.rect(0, HEAD, LABEL, H - HEAD); ctx.clip();
    shown.forEach(function (lane) {
      var y = laneY(lane);
      if (lane.reminders) return text('reminders', 8, y + LANE_MIN / 2, colours.accent, '600 12px -apple-system, sans-serif', LABEL - 12);
      text('#' + lane.name, 8, y + 13, colours.series[lane.slot] || colours.soft, '600 12px -apple-system, sans-serif', LABEL - 12);
      text(lane.minutes ? hm(lane.minutes) + ' logged' : 'no time logged', 8, y + 28, colours.soft, '10px -apple-system, sans-serif', LABEL - 12);
    });
    ctx.restore();
    if (drag && drag.moved && drag.note) { var wide = text(drag.note, -999, -999, colours.ink, '600 11px -apple-system, sans-serif') + 12; box(Math.min(drag.x + 10, W - wide), drag.y - 26, wide, 20, colours.accent, 1); text(drag.note, Math.min(drag.x + 10, W - wide) + 6, drag.y - 16, '#000', '600 11px -apple-system, sans-serif'); }
    toolbar(view);
  }

  function toolbar() {
    var start = period(), exact = Math.abs(start - state.left) * state.ppm < 2 && Math.abs(nextOf(state.scale, start) - state.left - span()) * state.ppm < 2;
    var from = state.left, to = state.left + span();
    document.getElementById('tl-title').textContent = exact ? titleOf(state.scale, start)
      : floorDay(from) === floorDay(to - 1) ? fmt(from, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }) + ' · ' + clock(from) + '–' + clock(to)
      : fmt(from, { day: 'numeric', month: 'short' }) + ' – ' + fmt(to - 1, { day: 'numeric', month: 'short', year: 'numeric' });
    Array.prototype.forEach.call(document.querySelectorAll('[data-scale]'), function (button) { button.classList.toggle('on', button.dataset.scale === state.scale); });
    var hidden = function (wanted) { var seen = {}; D.items.forEach(function (item) { if (wanted(item)) seen[item.id] = 1; }); return Object.keys(seen).length; };
    document.getElementById('tl-done-note').textContent = state.done ? '' : ' (' + hidden(function (item) { return item.status === 'done'; }) + ' hidden)';
    document.getElementById('tl-undated-note').textContent = state.undated ? '' : ' (' + hidden(function (item) { return item.status === 'open' && !item.due && !item.blocks.length; }) + ' hidden)';
  }
  function describe(hit) {
    if (!hit) { var chosen = D.items.filter(function (item) { return item.id === state.sel; })[0]; return chosen ? told(chosen) : ''; }
    if (hit.reminder) return 'Reminder at ' + fmt(hit.reminder.at, { day: 'numeric', month: 'short' }) + ' ' + clock(hit.reminder.at) + '  ·  ' + hit.reminder.text;
    if (hit.line) return hit.line.text + '  ·  ' + clock(hit.line.at[0]) + '–' + clock(hit.line.at[1]) + '  ·  ' + hm(hit.line.at[1] - hit.line.at[0]);
    if (hit.block) return hit.span.item.text + '  ·  clock ' + fmt(hit.block[0], { day: 'numeric', month: 'short' }) + ' ' + clock(hit.block[0]) + '–' + clock(hit.block[1]) + '  ·  ' + hm(hit.block[1] - hit.block[0]);
    return told(hit.span.item);
  }
  function told(item) {
    var parts = [item.text, (item.areas.length ? item.areas : [INBOX]).map(function (area) { return '#' + area; }).join(' '), 'starts ' + fmt(dayOf(item.begins), { day: 'numeric', month: 'short' })];
    if (item.due) parts.push('due ' + fmt(dayOf(item.due), { day: 'numeric', month: 'short' }));
    if (item.done) parts.push('done ' + fmt(dayOf(item.done), { day: 'numeric', month: 'short' }));
    if (item.minutes) parts.push(hm(item.minutes) + ' logged');
    return parts.join('  ·  ');
  }
  function changed() {
    movedAt = Date.now();
    var days = span() / DAY;
    state.scale = days <= 0.2 ? 'hour' : days <= 2.5 ? 'day' : days <= 16 ? 'week' : days <= 100 ? 'month' : 'year';
    remember(); draw();
  }

  function send(fields) {
    var query = Object.keys(fields).map(function (key) { return key + '=' + encodeURIComponent(fields[key]); }).join('&');
    remember();
    location.href = 'about:blank?ariadne-drop=' + Date.now() + '&look=' + encodeURIComponent(look()) + '&' + query;
  }
  function at(event) { var frame = canvas.getBoundingClientRect(); return { x: event.clientX - frame.left, y: event.clientY - frame.top }; }
  function hitAt(p) {
    if (p.x < LABEL || p.y < HEAD) return null;
    for (var i = hits.length - 1; i >= 0; i--) { var hit = hits[i]; if (p.x >= hit.x0 && p.x <= hit.x1 && p.y >= hit.y0 && p.y <= hit.y1) return hit; }
    return null;
  }
  function grip(hit, p) {
    if (!hit || !hit.span || hit.block || !hit.edges) return '';
    var sp = hit.span, right = sp.due !== undefined ? x(sp.due) : hit.bar1;
    if (Math.abs(p.x - right) <= EDGE && p.x <= hit.bar1 + EDGE) return 'due';
    if (Math.abs(p.x - hit.x0) <= EDGE) return 'start';
    return p.x <= hit.bar1 ? 'move' : '';
  }
  function laneAt(y) {
    return lanes.filter(function (lane) { return lane.shown && !lane.reminders && y >= laneY(lane) && y < laneY(lane) + Math.max(LANE_MIN, STRIP + lane.height * ROW + PAD); })[0];
  }
  function areaOf(lane) { return lane.name === INBOX && !D.areas.some(function (area) { return area.name === INBOX; }) ? '' : lane.name; }
  function dragged(p) {
    var over = drag.grip === 'move' && p.y >= HEAD ? laneAt(p.y) : null;
    drag.lane = over && over !== drag.span.lane ? over : null;
    if (drag.lane) { drag.from = drag.span.from; drag.to = drag.span.to; drag.due = drag.span.due; drag.bad = false; drag.note = '#' + drag.span.lane.name + ' → #' + drag.lane.name; drag.x = p.x; drag.y = p.y; return; }
    var sp = drag.span, by = Math.round((p.x - drag.x0) / (state.ppm * DAY)) * DAY, note = [];
    var begins = dayOf(sp.item.begins), due = sp.item.due ? dayOf(sp.item.due) : null;
    drag.start = drag.grip === 'due' ? null : begins + by;
    drag.dueDay = drag.grip === 'start' ? null : due === null ? (drag.grip === 'due' ? floorDay(state.left + (p.x - LABEL) / state.ppm) : null) : due + by;
    var start = drag.start === null ? begins : drag.start, end = drag.dueDay === null ? due : drag.dueDay;
    drag.bad = end !== null && start > end;
    drag.from = Math.min(start, end === null ? sp.from : end); drag.due = end === null ? undefined : end + DAY;
    drag.to = end === null ? sp.to : Math.max(end + DAY, sp.state === 'late' || end < today ? today + DAY : 0);
    if (drag.start !== null) note.push('starts ' + fmt(start, { weekday: 'short', day: 'numeric', month: 'short' }));
    if (drag.dueDay !== null) note.push('due ' + fmt(end, { weekday: 'short', day: 'numeric', month: 'short' }));
    drag.note = drag.bad ? 'cannot start after it is due' : note.join(' · ');
    drag.x = p.x; drag.y = p.y;
  }

  canvas.addEventListener('pointerdown', function (event) {
    var p = at(event), hit = hitAt(p), kind = grip(hit, p);
    drag = kind ? { grip: kind, span: hit.span, x0: p.x, y0: p.y, moved: false } : { pan: true, x0: p.x, y0: p.y, left: state.left, scroll: state.scroll, hit: hit, moved: false };
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener('pointermove', function (event) {
    var p = at(event);
    if (!drag) {
      var hit = hitAt(p), kind = grip(hit, p);
      canvas.style.cursor = kind === 'move' ? 'move' : kind ? 'ew-resize' : hit ? 'pointer' : 'default';
      if (hit !== hover) { hover = hit; info.textContent = describe(hit); }
      return;
    }
    if (!drag.moved && Math.abs(p.x - drag.x0) + Math.abs(p.y - drag.y0) < 4) return;
    drag.moved = true;
    if (drag.pan) { state.left = drag.left - (p.x - drag.x0) / state.ppm; state.scroll = drag.scroll - (p.y - drag.y0); changed(); }
    else { dragged(p); info.textContent = sp_text(drag); draw(); }
  });
  function sp_text(d) { return d.span.item.text + '  ·  ' + d.note; }
  canvas.addEventListener('pointerup', function (event) {
    var done = drag; drag = null;
    if (!done) return;
    if (!done.moved) {
      var hit = done.pan ? done.hit : hitAt(at(event));
      state.sel = hit && hit.span && state.sel !== hit.span.item.id ? hit.span.item.id : '';
      info.textContent = describe(hit && hit.span ? hit : null); remember(); return draw();
    }
    if (done.pan) return;
    if (done.lane) return send({ item: done.span.item.id, retag: 1, from: areaOf(done.span.lane), to: areaOf(done.lane) });
    var fields = { item: done.span.item.id };
    if (done.start !== null && done.start !== dayOf(done.span.item.begins)) fields.start = iso(done.start);
    if (done.dueDay !== null && (!done.span.item.due || done.dueDay !== dayOf(done.span.item.due))) fields.due = iso(done.dueDay);
    if (done.bad || (!fields.start && !fields.due)) return draw();
    send(fields);
  });
  canvas.addEventListener('dblclick', function (event) { var hit = hitAt(at(event)); if (hit && hit.span) send({ item: hit.span.item.id, edit: 1 }); });
  function zoomTo(ppm, px) {
    var under = state.left + (px - LABEL) / state.ppm;
    state.ppm = Math.min(60, Math.max(0.0003, ppm));
    state.left = under - (px - LABEL) / state.ppm;
  }
  // WebKit reports a trackpad pinch as gesture events, not as a wheel with the control key down
  var pinch = null;
  document.addEventListener('gesturestart', function (event) { event.preventDefault(); pinch = { ppm: state.ppm, x: at(event).x }; drag = null; });
  document.addEventListener('gesturechange', function (event) {
    event.preventDefault();
    if (!pinch) return;
    zoomTo(pinch.ppm * event.scale, Math.max(pinch.x, LABEL)); changed();
  });
  document.addEventListener('gestureend', function (event) { event.preventDefault(); pinch = null; });
  canvas.addEventListener('wheel', function (event) {
    event.preventDefault();
    var p = at(event);
    if (pinch) return;
    if (event.ctrlKey || event.metaKey || event.altKey) zoomTo(state.ppm * Math.exp(-event.deltaY * 0.01), p.x);
    else { state.left += (event.deltaX + (event.shiftKey ? event.deltaY : 0)) / state.ppm; state.scroll += event.shiftKey ? 0 : event.deltaY; }
    changed();
  }, { passive: false });

  document.getElementById('tl-bar').addEventListener('click', function (event) {
    var button = event.target.closest('button'); if (!button) return;
    if (button.dataset.zoom) { zoomTo(state.ppm * (button.dataset.zoom === 'in' ? 1.6 : 1 / 1.6), (W + LABEL) / 2); return changed(); }
    var start = period();
    if (button.dataset.scale) { var anchor = now >= state.left && now < state.left + span() ? now : state.left + 0.01; state.scale = button.dataset.scale; return goTo(startOf(state.scale, anchor)); }
    if (button.dataset.go === 'prev') return goTo(startOf(state.scale, start - 1));
    if (button.dataset.go === 'next') return goTo(nextOf(state.scale, start));
    goTo(startOf(state.scale, now));
  });
  ['done', 'undated'].forEach(function (name) {
    var check = document.getElementById('tl-' + name);
    check.addEventListener('change', function () { state[name] = check.checked; build(); held = null; changed(); });
  });
  window.addEventListener('resize', draw);

  function open() {
    var frame = canvas.parentNode.getBoundingClientRect();
    W = Math.floor(frame.width); H = Math.floor(frame.height);
    var seen = recalled(), wanted = D.window ? D.window.join('-') : '';
    if (seen) Object.keys(state).forEach(function (key) { if (seen[key] !== undefined) state[key] = seen[key]; });
    if (D.window && state.asked !== wanted) { fit(D.window[0], D.window[1]); state.scroll = 0; }
    else if (!seen) fit(startOf('month', now), nextOf('month', startOf('month', now)));
    state.asked = wanted;
    document.getElementById('tl-done').checked = state.done; document.getElementById('tl-undated').checked = state.undated;
    build(); changed(); info.textContent = describe(null);
  }
  open();
})();
