(function () {
  var EDGE = 5;
  var dragged = null;
  var slot = document.createElement('div');
  slot.className = 'slot';

  function closest(node, selector) {
    var element = node && node.nodeType === 3 ? node.parentNode : node;
    return element && element.closest ? element.closest(selector) : null;
  }

  function cardsOf(list) {
    return Array.prototype.filter.call(list.children, function (card) { return card !== dragged && card !== slot; });
  }

  function atItsEdge(card, y) {
    var box = card.getBoundingClientRect();
    return y - box.top < EDGE || box.bottom - y < EDGE;
  }

  function takesTheDragged(project, y) {
    return project && project !== dragged && dragged.dataset.kind !== 'project' && !atItsEdge(project, y);
  }

  function listAt(event) {
    var column = closest(event.target, '.column');
    var project = closest(event.target, '.item.project');
    if (!column) return null;
    return takesTheDragged(project, event.clientY) ? project.querySelector('.tasks') : column.querySelector('.cards');
  }

  function cardBelow(list, y) {
    var below = cardsOf(list).filter(function (card) {
      var box = card.getBoundingClientRect();
      return y < box.top + box.height / 2;
    });
    return below[0] || null;
  }

  function nextCard(node) {
    var next = node.nextElementSibling;
    return next === dragged || next === slot ? nextCard(next) : next;
  }

  function lit(kind) {
    Array.prototype.forEach.call(document.querySelectorAll('.kind'), function (other) { other.classList.toggle('over', other === kind); });
  }

  function send(fields) {
    var query = Object.keys(fields).map(function (key) { return key + '=' + encodeURIComponent(fields[key]); }).join('&');
    location.href = 'about:blank?ariadne-drop=' + Date.now() + '&at=' + Math.round(window.scrollY) + '&' + query;
  }

  function placeOf(list) {
    var before = nextCard(slot);
    return {
      item: dragged.dataset.id,
      from: closest(dragged, '.column').dataset.area,
      under: dragged.parentNode.dataset.project || '',
      to: closest(list, '.column').dataset.area,
      into: list.dataset.project || '',
      before: before ? before.dataset.id : ''
    };
  }

  function staysPut(list) {
    return list === dragged.parentNode && nextCard(slot) === nextCard(dragged);
  }

  document.addEventListener('dragstart', function (event) {
    dragged = closest(event.target, '.item');
    if (!dragged) return;
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('text/plain', dragged.dataset.id);
    document.body.classList.add('dragging');
  });

  document.addEventListener('dragover', function (event) {
    if (!dragged) return;
    var kind = closest(event.target, '.kind');
    var list = kind ? null : listAt(event);
    lit(kind);
    if (!kind && !list) return slot.remove();
    event.preventDefault();
    if (list) list.insertBefore(slot, cardBelow(list, event.clientY));
    else slot.remove();
  });

  document.addEventListener('drop', function (event) {
    if (!dragged) return;
    event.preventDefault();
    var kind = closest(event.target, '.kind');
    var list = slot.parentNode;
    if (kind) send({ item: dragged.dataset.id, kind: kind.dataset.kind });
    else if (list && !staysPut(list)) send(placeOf(list));
  });

  document.addEventListener('dblclick', function (event) {
    var card = closest(event.target, '.item');
    if (card) send({ item: card.dataset.id, edit: 1 });
  });

  document.addEventListener('dragend', function () {
    slot.remove();
    lit(null);
    document.body.classList.remove('dragging');
    dragged = null;
  });
})();
