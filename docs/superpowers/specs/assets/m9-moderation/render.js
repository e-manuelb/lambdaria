const root = document.getElementById('root');
root.dataset.theme = MODE; document.documentElement.lang = LANG;
root.innerHTML = SCREENS[SCREEN]();
paintIcons(root);
root.querySelectorAll('canvas[data-map]').forEach(cv => {
  const k = +cv.dataset.map || 6, night = MODE === 'night';
  const { ox, oy } = drawMap(cv, night, k);
  const dot = (x, y, cls) => { const l = (x + .5) * k - ox, t = (y + .5) * k - oy; if (l > 3 && t > 3 && l < cv.width - 3 && t < cv.height - 3) cv.parentElement.insertAdjacentHTML('beforeend', `<i class="dot ${cls}" style="left:${l}px;top:${t}px"></i>`); };
  [[25, 19], [15, 22], [27, 26], [19, 16], [12, 20]].forEach(([x, y]) => dot(x, y, ''));
  dot(21, 23, 'me');
});

// Overflow check, read with --dump-dom: boxes past the screen and labels wider than their button.
document.fonts.ready.then(() => {
  const bad = [];
  root.querySelectorAll('.panel,.btn,.opt,.chip,.tabs button,.field').forEach(el => {
    const r = el.getBoundingClientRect(), body = el.closest('.body');
    if (r.left < -0.5 || r.right > innerWidth + 0.5) bad.push('x ' + el.className + ' ' + el.textContent.trim().slice(0, 30));
    if (!body && (r.top < -0.5 || r.bottom > innerHeight + 0.5)) bad.push('y ' + el.className + ' ' + el.textContent.trim().slice(0, 30));
    if (el.scrollWidth > el.clientWidth + 1 && !el.classList.contains('panel')) bad.push('w ' + el.className + ' ' + el.textContent.trim().slice(0, 30));
  });
  const body = root.querySelector('.body');
  if (body && body.scrollWidth > body.clientWidth + 1) bad.push('w body');
  if (root.innerHTML.includes('??')) bad.push('missing text');
  document.body.dataset.bad = bad.join(' | ') || 'ok';
  document.body.dataset.scroll = body ? body.scrollHeight - body.clientHeight : 0;
  if (parent !== window) parent.postMessage({ id: location.search, bad: document.body.dataset.bad, scroll: +document.body.dataset.scroll }, '*');
});
