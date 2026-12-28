// A handle avoids native drag-and-drop interception in WebView2 and keeps
// title editing, text selection and the switches independent of reordering.
export function bindTaskOrder(container, onMove) {
  const cards = () => [...container.querySelectorAll('.reminder-card')];
  const positions = cards();
  function commit(card) {
    const from = positions.indexOf(card);
    const to = cards().indexOf(card);
    if (from !== to) onMove(from, to);
  }
  for (const card of positions) {
    const handle = card.querySelector('.task-grip');
    handle.onkeydown = event => {
      const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
      if (!step) return;
      event.preventDefault();
      const target = positions[positions.indexOf(card) + step];
      if (!target) return;
      if (step < 0) target.before(card);
      else target.after(card);
      commit(card);
    };
    handle.onpointerdown = event => {
      if (event.button !== 0 || !event.isPrimary || positions.length < 2) return;
      event.preventDefault();
      const pointer = event.pointerId;
      let y = event.clientY;
      let frame;
      const lastY = event.clientY;
      const offset = y - card.getBoundingClientRect().top;
      // Capture on a stationary parent: moving the captured node releases
      // pointer capture in Chromium.
      container.setPointerCapture(pointer);
      function place() {
        const target = cards().find(other => {
          if (card === other) return false;
          const rect = other.getBoundingClientRect();
          return y < rect.top + rect.height / 2;
        });
        if (card.nextElementSibling !== (target || null)) {
          container.insertBefore(card, target || null);
        }
      }
      function move() {
        if (!card.isConnected) return;
        const scroll = y < 44 ? -10 : y > window.innerHeight - 44 ? 10 : 0;
        if (scroll) window.scrollBy(0, scroll);
        place();
        card.style.transform = '';
        const top = card.getBoundingClientRect().top;
        card.style.transform = 'translateY(' + (y - top - offset) + 'px)';
        frame = requestAnimationFrame(move);
      }
      container.onpointermove = e => {
        if (e.pointerId !== pointer) return;
        y = e.clientY;
        if (!frame && Math.abs(y - lastY) > 3) {
          card.classList.add('moving');
          move();
        }
      };
      function finish(e) {
        if (e.pointerId !== pointer) return;
        container.onpointermove =
          container.onpointercancel =
          container.onpointerup =
          container.onlostpointercapture =
            null;
        cancelAnimationFrame(frame);
        card.classList.remove('moving');
        card.style.transform = '';
        if (e.type === 'pointerup') {
          if (!frame) return;
          y = e.clientY;
          place();
          commit(card);
        } else {
          container.append(...positions);
        }
      }
      container.onpointerup = container.onpointercancel = container.onlostpointercapture = finish;
    };
  }
}
