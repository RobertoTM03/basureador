import { renderAsync } from 'docx-preview';
import * as XLSX from 'xlsx';

// mount(container, url, ext, isCurrent) -> Promise<{dispose}>
// Descarga el archivo y lo dibuja dentro de container. Nunca toca la red: url es del protocolo local.
async function load(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(window.tr('No se pudo leer el archivo'));
  return r.arrayBuffer();
}

// window.tr() lo define la interfaz (assets/i18n.js).
const el = (tag, cls, text) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};

async function mountDocx(box, buf) {
  const style = el('div'), body = el('div', 'od-docx');
  box.append(style, body);
  // renderAltChunks: false — esa opción mete en un iframe el HTML que traiga el documento, y se ejecutaría.
  await renderAsync(buf, body, style, { inWrapper: true, ignoreWidth: false, ignoreHeight: false, breakPages: true, useBase64URL: true, renderAltChunks: false });
  disarmLinks(body);
  return () => {};
}

// Los enlaces de un documento no son de fiar: solo se conservan los que saltan dentro del propio documento.
// El resto pierde el destino, que queda a la vista al pasar el ratón.
function disarmLinks(root) {
  root.querySelectorAll('a, area').forEach(a => {
    const href = a.getAttribute('href') ?? a.getAttribute('xlink:href');
    if (href == null || href.startsWith('#')) return;
    a.removeAttribute('href');
    a.removeAttribute('xlink:href');
    if (href) a.title = href;
  });
}

const colName = n => { let s = ''; for (n++; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s; return s; };
const MAX_ROWS = 1000, MAX_COLS = 60;

async function mountSheet(box, buf) {
  const wb = XLSX.read(buf, { type: 'array', cellDates: true, cellStyles: false });
  const wrap = el('div', 'od-sheet'), tabs = el('div', 'od-tabs'), grid = el('div', 'od-grid'), trunc = el('span', 'od-trunc');
  wrap.append(tabs, grid); box.append(wrap);
  const draw = name => {
    [...tabs.querySelectorAll('.od-tab')].forEach(t => t.classList.toggle('on', t.dataset.n === name));
    grid.replaceChildren(); trunc.textContent = '';
    const ws = wb.Sheets[name];
    if (!ws || !ws['!ref']) { grid.append(el('p', 'od-note', window.tr('Hoja vacía.'))); return; }
    const full = XLSX.utils.decode_range(ws['!ref']);
    const rng = { s: full.s, e: { r: Math.min(full.e.r, full.s.r + MAX_ROWS - 1), c: Math.min(full.e.c, full.s.c + MAX_COLS - 1) } };
    const rows = XLSX.utils.sheet_to_json(ws, { header: 1, raw: false, defval: '', range: rng, blankrows: true });
    const t = el('table'), head = el('tr');
    head.append(el('th'));
    for (let c = 0; c <= rng.e.c - rng.s.c; c++) head.append(el('th', null, colName(rng.s.c + c)));
    t.append(head);
    rows.forEach((row, i) => {
      const tr = el('tr');
      tr.append(el('th', null, String(rng.s.r + i + 1)));
      for (let c = 0; c <= rng.e.c - rng.s.c; c++) tr.append(el('td', null, row[c] == null ? '' : String(row[c])));
      t.append(tr);
    });
    grid.append(t);
    if (full.e.r > rng.e.r || full.e.c > rng.e.c) {
      trunc.textContent = window.tr('Se muestran {r} de {tr} filas y {c} de {tc} columnas', { r: rng.e.r - rng.s.r + 1, tr: full.e.r - full.s.r + 1, c: rng.e.c - rng.s.c + 1, tc: full.e.c - full.s.c + 1 });
    }
  };
  wb.SheetNames.forEach(n => {
    const b = el('button', 'od-tab', n); b.dataset.n = n; b.onclick = () => draw(n); tabs.append(b);
  });
  tabs.append(trunc);
  if (!wb.SheetNames.length) throw new Error(window.tr('El libro no tiene hojas'));
  draw(wb.SheetNames[0]);
  return () => {};
}

async function mount(container, url, ext, alive) {
  const buf = await load(url);
  if (alive && !alive()) return { dispose() {} };
  const box = el('div', 'od-root');
  container.append(box);
  let dispose;
  try {
    dispose = ext === 'docx' ? await mountDocx(box, buf) : await mountSheet(box, buf);
  } catch (err) {
    box.remove();
    const m = String((err && err.message) || err);
    throw new Error(/zip|central directory|corrupt|end of data|invalid|signature/i.test(m) ? window.tr('El archivo está dañado o no es un documento válido.') : m);
  }
  return { dispose: () => { try { dispose(); } catch {} box.remove(); } };
}

window.DocView = { mount };
