#!/usr/bin/env python3
"""Servir l'atelier local de plans ASCII avec le validateur du jeu."""

import argparse
import json
import sys
from collections import Counter
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import plan


PAGE = r"""<!doctype html>
<html lang="fr">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Atelier des plans</title>
<style>
body{font:1rem system-ui;max-width:90rem;margin:auto;padding:1rem}
form{display:flex;flex-wrap:wrap;gap:.6rem;align-items:center}
label[for=ascii],textarea{flex-basis:100%}
textarea{box-sizing:border-box;width:100%;font:1rem monospace;tab-size:4}
iframe{width:100%;height:28rem;border:1px solid #999}
#status{white-space:pre-wrap}
#damier{display:grid;width:max-content;gap:1px;background:#a5adb5;padding:1px}
#grille{overflow:auto;max-height:65vh;margin:1rem 0}
.case{width:24px;height:24px;border:0;padding:0;cursor:crosshair;color:#14181c;font:12px monospace}
.case:focus-visible{outline:2px solid black;outline-offset:-2px}
.case[data-error=true]{outline:2px solid #d03b33;outline-offset:-2px}
fieldset{margin-block:1rem}
#types{display:flex;flex-wrap:wrap;gap:.45rem}
#types button{background:var(--couleur);color:#14181c;border:2px solid transparent;padding:.35rem}
#types button[aria-pressed=true]{border-color:#14181c}
</style>
<h1>Atelier des plans</h1>
<fieldset>
  <legend>Classe utilisée pour valider le plan</legend>
  <label for="classe">Classe de référence</label>
  <select id="classe"></select>
  <button type="button" id="charger">Charger le plan de la classe</button>
  <button type="button" id="vierge">Partir d’une page vide</button>
  <p id="cadre"></p>
</fieldset>
<fieldset>
  <legend>Dimensions du damier en mètres</legend>
  <label>Longueur <input id="longueur" type="number" min="1" max="200" value="30"></label>
  <label>Largeur <input id="largeur" type="number" min="1" max="200" value="18"></label>
  <button type="button" id="dimensionner">Appliquer les dimensions</button>
</fieldset>
<fieldset>
  <legend>Palette</legend>
  <div id="types"></div>
  <div id="systemes" aria-label="Salles de système de la classe"></div>
  <label><input id="rectangle" type="checkbox" checked> Tracer ou gommer par deux coins</label>
  <p>
    <label>Pièce à peindre <select id="pieces"></select></label>
    <button type="button" id="nouvelle">Nouvelle pièce du type choisi</button>
    <label>Catégorie système <input id="categorie" list="categories" placeholder="ex. power"></label>
    <datalist id="categories"></datalist>
  </p>
</fieldset>
<div id="grille"><div id="damier" aria-label="Damier du plan"></div></div>
<form>
  <label for="ascii">Plan ASCII</label>
  <textarea id="ascii" rows="20" wrap="off" spellcheck="false" required></textarea>
  <button type="button" id="importer">Reporter l’ASCII sur le damier</button>
  <button id="tester" disabled>Tester et afficher</button>
</form>
<p>Une case vaut un mètre. Choisis une couleur puis clique sur les deux coins opposés de la pièce.
Pour une porte intérieure, clique sur deux cases voisines de part et d’autre de la cloison.
Le test utilise les dimensions et les exigences de la classe de référence.</p>
<p id="status" role="status"></p>
<button type="button" id="reparer" hidden>Compléter le rectangle de la pièce</button>
<button type="button" id="separer" hidden>Séparer les cabines en pièces distinctes</button>
<iframe title="Dernier plan accepté" sandbox hidden></iframe>
<script>
const get = id => document.getElementById(id);
const classe = get('classe'), ascii = get('ascii'), status = get('status');
const tester = get('tester'), charger = get('charger'), vierge = get('vierge');
const preview = document.querySelector('iframe');
const damier = get('damier'), pieces = get('pieces'), categorie = get('categorie');
const palette = {
  bridge: ['Passerelle', '#5b8fd9'], airlock: ['Sas', '#77c9d4'],
  corridor: ['Couloir', '#a8afb7'], quarters: ['Cabines de l’équipage', '#c98a6b'],
  mess: ['Carré', '#e0a050'], system_room: ['Salle de système', '#6aa88a'],
  module_bay: ['Emplacement de module', '#a68fd0'], door: ['Porte intérieure', '#f7edaa'],
  exit: ['Porte extérieure', '#f0b429'], empty: ['Vide / gomme', '#f1f3f5']
};
const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
let brush = 'bridge', width = 30, height = 18;
let cells = blank(width, height), rooms = new Map();
let firstCell = null, openings = new Map();
let brokenRoom = null;
let classes;
function blank(w, h) {
  return Array.from({length: h}, () => Array(w).fill('.'));
}
function syncAscii() {
  const rows = cells.map(row => row.join('').replace(/\.+$/, '') || '.');
  const used = new Set(cells.flat().filter(mark => letters.includes(mark)));
  const legend = [...rooms].filter(([letter]) => used.has(letter))
    .map(([letter, room]) => [letter, room.id, room.kind, room.category].filter(Boolean).join(' '));
  ascii.value = rows.join('\n') + '\n\n' + legend.join('\n') + '\n';
}
function paintCell(button, x, y) {
  const mark = cells[y][x];
  const kind = mark === '.' ? 'empty' : mark === '*' ? 'exit' :
    mark === mark.toLowerCase() ? 'door' : (rooms.get(mark)?.kind ?? 'empty');
  button.style.background = palette[kind]?.[1] ?? palette.empty[1];
  button.textContent = mark === '.' ? '' : mark;
  for (const [dx, dy, side] of [[-1, 0, 'Left'], [1, 0, 'Right'], [0, -1, 'Top'], [0, 1, 'Bottom']]) {
    const key = edgeKey([x, y], [x + dx, y + dy]);
    button.style['border' + side] = openings.has(key) ? '3px solid #fff4a8' : '';
  }
  button.setAttribute('aria-label', `Case ${x + 1}, ${y + 1} · ${palette[kind]?.[0] ?? mark}`);
}
function renderGrid() {
  get('longueur').value = width;
  get('largeur').value = height;
  damier.style.gridTemplateColumns = `repeat(${width}, 24px)`;
  const fragment = document.createDocumentFragment();
  cells.forEach((row, y) => row.forEach((_, x) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'case';
    button.dataset.x = x;
    button.dataset.y = y;
    paintCell(button, x, y);
    fragment.append(button);
  }));
  damier.replaceChildren(fragment);
}
function listRooms(selected) {
  pieces.replaceChildren();
  for (const [letter, room] of rooms) {
    if (brush === 'door' || room.kind === brush) pieces.add(new Option(`${letter} · ${room.id}`, letter));
  }
  if ([...pieces.options].some(option => option.value === selected)) pieces.value = selected;
}
function selectBrush(kind) {
  brush = kind;
  firstCell = null;
  for (const button of get('types').children) {
    button.setAttribute('aria-pressed', String(button.dataset.kind === kind));
  }
  listRooms();
  get('nouvelle').disabled = ['empty', 'door', 'exit'].includes(kind);
  categorie.disabled = kind !== 'system_room';
}
function addRoom() {
  const letter = [...letters].find(candidate => !rooms.has(candidate));
  if (!letter) throw new Error('Les 26 lettres ASCII sont déjà attribuées.');
  const category = brush === 'system_room' ? categorie.value.trim() : '';
  if (brush === 'system_room' && !/^[a-z][a-z0-9_]*$/.test(category)) {
    throw new Error('Indique la catégorie de la salle de système.');
  }
  const base = category || brush;
  let id = base;
  for (let suffix = 2; [...rooms.values()].some(room => room.id === id); suffix++) id = base + '_' + suffix;
  rooms.set(letter, {id, kind: brush, category});
  listRooms(letter);
  return letter;
}
for (const [kind, [label, colour]] of Object.entries(palette)) {
  const button = document.createElement('button');
  button.type = 'button';
  button.textContent = ['empty', 'door', 'exit'].includes(kind) ? label : `${label} (${kind})`;
  button.dataset.kind = kind;
  button.style.setProperty('--couleur', colour);
  button.onclick = () => selectBrush(kind);
  get('types').append(button);
}
get('nouvelle').onclick = () => {
  try { addRoom(); } catch (error) { status.textContent = error.message; }
};
damier.onclick = event => {
  const button = event.target.closest('.case');
  if (!button || tester.disabled && classes) return;
  const x = Number(button.dataset.x), y = Number(button.dataset.y);
  try {
    if (ascii.value !== ascii.defaultValue) throw new Error('Reporte d’abord le texte ASCII sur le damier.');
    if (brush === 'door') {
      if (!firstCell) {
        firstCell = [x, y];
        status.textContent = 'Clique sur la case voisine dans l’autre pièce.';
        return;
      }
      const start = firstCell;
      firstCell = null;
      if (Math.abs(start[0] - x) + Math.abs(start[1] - y) !== 1) throw new Error('Choisis deux cases voisines.');
      const end = [x, y], key = edgeKey(start, end);
      if (openings.has(key)) openings.delete(key);
      else {
        const from = cells[start[1]][start[0]], to = cells[y][x];
        if (!rooms.has(from) || !rooms.has(to) || from === to) {
          throw new Error('La porte doit relier deux pièces distinctes sur des cases voisines.');
        }
        openings.set(key, [start, end]);
      }
      renderGrid();
      status.textContent = openings.has(key) ? 'Porte posée.' : 'Porte retirée.';
      return;
    }
    let mark;
    if (brush === 'empty') {
      if (!get('rectangle').checked) {
        eraseArea(x, y, x, y);
        return;
      } else {
        if (!firstCell) {
          firstCell = [x, y];
          status.textContent = 'Clique sur le coin opposé de la zone à effacer.';
          return;
        }
        const [ax, ay] = firstCell;
        firstCell = null;
        eraseArea(Math.min(ax, x), Math.min(ay, y), Math.max(ax, x), Math.max(ay, y));
        return;
      }
    }
    else if (brush === 'exit') {
      if (cells[y][x] === '.') throw new Error('Place la porte sur une case occupée, au bord d’une pièce.');
      mark = '*';
    } else if (get('rectangle').checked) {
      if (!firstCell) {
        firstCell = [x, y];
        status.textContent = 'Clique sur le coin opposé de la pièce.';
        return;
      }
      const [ax, ay] = firstCell;
      firstCell = null;
      mark = pieces.value;
      const left = Math.min(ax, x), right = Math.max(ax, x);
      const top = Math.min(ay, y), bottom = Math.max(ay, y);
      const selectedExists = Boolean(mark) && cells.some(row => row.includes(mark));
      const overlapsSelected = selectedExists && cells.slice(top, bottom + 1)
        .some(row => row.slice(left, right + 1).includes(mark));
      const separate = selectedExists && !overlapsSelected && !['bridge', 'system_room'].includes(brush);
      for (let row = top; row <= bottom; row++) {
        for (let col = left; col <= right; col++) {
          if (cells[row][col] !== '.' && (separate || cells[row][col] !== mark)) {
            throw new Error('Le rectangle recouvre une autre pièce ou une ouverture.');
          }
        }
      }
      if (!mark || separate) mark = addRoom();
      cells.forEach((row, yy) => row.forEach((value, xx) => {
        if (value === mark) row[xx] = '.';
      }));
      for (let row = top; row <= bottom; row++) cells[row].fill(mark, left, right + 1);
      renderGrid();
      status.textContent = 'Pièce tracée.';
      sync();
      return;
    } else mark = pieces.value || addRoom();
    cells[y][x] = mark;
    paintCell(button, x, y);
    sync();
  } catch (error) { status.textContent = error.message; }
};
function edgeKey(a, b) {
  return [a.join(','), b.join(',')].sort().join('/');
}
function eraseArea(left, top, right, bottom) {
  for (let y = top; y <= bottom; y++) cells[y].fill('.', left, right + 1);
  for (const [key, edge] of openings) {
    if (edge.some(([x, y]) => x >= left && x <= right && y >= top && y <= bottom)) {
      openings.delete(key);
    }
  }
  renderGrid();
  sync();
  status.textContent = 'Zone effacée.';
}
get('rectangle').onchange = () => { firstCell = null; };
function sync() {
  syncAscii();
  ascii.defaultValue = ascii.value;
  showBrokenRoom(null);
}
function showBrokenRoom(letter) {
  brokenRoom = letter;
  get('reparer').hidden = !letter;
  get('separer').hidden = rooms.get(letter)?.kind !== 'quarters';
  for (const button of damier.children) {
    button.dataset.error = String(Boolean(letter) && button.textContent === letter);
  }
}
function cabinBlocks(letter) {
  const pending = new Set();
  cells.forEach((row, y) => row.forEach((mark, x) => {
    if (mark === letter) pending.add(y * width + x);
  }));
  const blocks = [];
  while (pending.size) {
    const seed = pending.values().next().value;
    pending.delete(seed);
    const block = [seed];
    for (const index of block) {
      const x = index % width, y = Math.floor(index / width);
      for (const [nx, ny] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
        if (nx < 0 || nx >= width || ny < 0 || ny >= height) continue;
        const next = ny * width + nx;
        if (pending.delete(next)) block.push(next);
      }
    }
    blocks.push(block.map(index => [index % width, Math.floor(index / width)]));
  }
  return blocks;
}
get('separer').onclick = () => {
  const room = rooms.get(brokenRoom);
  if (room?.kind !== 'quarters' || ascii.value !== ascii.defaultValue) return;
  const blocks = cabinBlocks(brokenRoom);
  if (blocks.length < 2 || blocks.some(block => {
    const xs = block.map(cell => cell[0]), ys = block.map(cell => cell[1]);
    return block.length !== (Math.max(...xs) - Math.min(...xs) + 1) *
      (Math.max(...ys) - Math.min(...ys) + 1);
  })) {
    status.textContent = 'Cette séparation exige plusieurs blocs déjà rectangulaires.';
    return;
  }
  if (cells.some(row => row.includes(brokenRoom.toLowerCase()))) {
    status.textContent = 'Retire d’abord les anciennes portes ASCII qui ciblent cette lettre.';
    return;
  }
  const free = [...letters].filter(letter => !rooms.has(letter));
  if (free.length < blocks.length - 1) {
    status.textContent = 'Il reste trop peu de lettres libres pour séparer ces cabines.';
    return;
  }
  const ids = new Set([...rooms.values()].map(item => item.id));
  let suffix = 2;
  blocks.slice(1).forEach((block, index) => {
    const letter = free[index];
    let id;
    do { id = room.id + '_' + suffix++; } while (ids.has(id));
    ids.add(id);
    rooms.set(letter, {...room, id});
    for (const [x, y] of block) cells[y][x] = letter;
  });
  listRooms();
  renderGrid();
  sync();
  status.textContent = `${blocks.length} cabines distinctes. Vérifie que chacune dispose d’une porte.`;
};
get('reparer').onclick = () => {
  if (!brokenRoom || ascii.value !== ascii.defaultValue) return;
  let left = width, right = -1, top = height, bottom = -1;
  cells.forEach((row, y) => row.forEach((mark, x) => {
    if (mark !== brokenRoom) return;
    left = Math.min(left, x); right = Math.max(right, x);
    top = Math.min(top, y); bottom = Math.max(bottom, y);
  }));
  if (right < 0) return;
  for (let y = top; y <= bottom; y++) {
    for (let x = left; x <= right; x++) {
      const mark = cells[y][x];
      if (rooms.has(mark) && mark !== brokenRoom) {
        status.textContent = `Le rectangle recouvrirait la pièce ${mark} en ligne ${y + 1}, colonne ${x + 1}. Retrace la pièce dans un espace libre.`;
        return;
      }
    }
  }
  for (let y = top; y <= bottom; y++) {
    for (let x = left; x <= right; x++) {
      if (cells[y][x] === '.') cells[y][x] = brokenRoom;
    }
  }
  const letter = brokenRoom;
  renderGrid();
  sync();
  status.textContent = `Rectangle de la pièce ${letter} complété. Tu peux relancer le test.`;
};
function bounds(w, h) {
  if (![w, h].every(n => Number.isInteger(n) && n >= 1 && n <= 200)) {
    throw new Error('Choisis une longueur et une largeur entre 1 et 200 m.');
  }
}
get('dimensionner').onclick = () => {
  try {
    if (ascii.value !== ascii.defaultValue) throw new Error('Reporte d’abord le texte ASCII sur le damier.');
    const w = get('longueur').valueAsNumber, h = get('largeur').valueAsNumber;
    bounds(w, h);
    if (cells.some((row, y) => row.some((mark, x) => mark !== '.' && (x >= w || y >= h)))) {
      throw new Error('Efface les cases occupées hors du nouveau cadre avant de le réduire.');
    }
    const next = blank(w, h);
    next.forEach((row, y) => row.forEach((_, x) => { row[x] = cells[y]?.[x] ?? '.'; }));
    [width, height, cells] = [w, h, next];
    renderGrid();
    sync();
  } catch (error) { status.textContent = error.message; }
};
function importAscii(source, hull = [width, height]) {
  const lines = source.split(/\r?\n/).filter(line => !line.trimStart().startsWith('#'));
  while (lines.length && !lines[0].trim()) lines.shift();
  const split = lines.findIndex(line => !line.trim());
  const rows = split < 0 ? lines : lines.slice(0, split);
  const legend = split < 0 ? [] : lines.slice(split + 1);
  const incoming = new Map();
  for (const line of legend.filter(line => line.trim())) {
    const [letter, id, kind, category, extra] = line.trim().split(/\s+/);
    if (!/^[A-Z]$/.test(letter) || !id || !palette[kind] ||
        ['empty', 'door', 'exit'].includes(kind) || extra || incoming.has(letter)) {
      throw new Error('Légende incorrecte : ' + line);
    }
    incoming.set(letter, {id, kind, category});
  }
  for (const row of rows) {
    for (const mark of row) {
      if (!'. *'.includes(mark) && !incoming.has(mark.toUpperCase())) {
        throw new Error('Signe absent de la légende : ' + mark);
      }
    }
  }
  const w = Math.max(hull[0], ...rows.map(row => row.length)), h = Math.max(hull[1], rows.length);
  bounds(w, h);
  const next = blank(w, h);
  rows.forEach((row, y) => [...row].forEach((mark, x) => { next[y][x] = mark === ' ' ? '.' : mark; }));
  [width, height, cells, rooms] = [w, h, next, incoming];
  openings.clear();
  firstCell = null;
  listRooms();
  renderGrid();
  sync();
}
get('importer').onclick = () => {
  try { importAscii(ascii.value); } catch (error) { status.textContent = error.message; }
};
function show(page) {
  preview.srcdoc = page;
  preview.hidden = false;
}
function load() {
  try {
    const reference = classes[classe.value];
    if (reference.ascii === null) throw new Error('Ce plan ne se représente pas en ASCII.');
    importAscii(reference.ascii, reference.hull);
    show(reference.page);
    status.textContent = 'Plan de référence chargé.';
  } catch (error) { status.textContent = error.message; }
}
charger.onclick = load;
function listCategories() {
  const reference = classes?.[classe.value];
  const categories = reference?.categories ?? [];
  get('cadre').textContent = reference ? `Cadre de la classe : ${reference.hull.slice(0, 2).join(' × ')} m` : '';
  tester.textContent = reference ? `Tester le plan pour ${classe.value} et afficher` : 'Tester et afficher';
  get('categories').replaceChildren(...categories.map(category => new Option(category)));
  const labels = {
    propulsion: 'Moteurs / propulsion', cargo: 'Soute cargo', power: 'Énergie',
    heat_rejection: 'Dissipation thermique', life_support: 'Support de vie',
    structure_armor: 'Structure et blindage', sensors_comms: 'Capteurs et communications',
    navigation: 'Navigation', medical: 'Infirmerie', security: 'Sécurité'
  };
  get('systemes').replaceChildren(...categories.map(category => {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = labels[category] ?? category;
    button.title = category;
    button.onclick = () => {
      selectBrush('system_room');
      categorie.value = category;
      pieces.value = [...rooms].find(([, room]) =>
        room.kind === 'system_room' && room.category === category)?.[0] ?? '';
      status.textContent = `Salle sélectionnée · ${button.textContent}`;
    };
    return button;
  }));
}
classe.onchange = listCategories;
vierge.onclick = () => {
  rooms.clear();
  openings.clear();
  firstCell = null;
  cells = blank(width, height);
  listRooms();
  renderGrid();
  sync();
  ascii.focus();
  preview.hidden = true;
  status.textContent = 'Éditeur vidé.';
};
selectBrush(brush);
renderGrid();
sync();
document.querySelector('form').onsubmit = async event => {
  event.preventDefault();
  const targetClass = classe.value;
  for (const control of [tester, charger, vierge, classe, ascii]) control.disabled = true;
  status.textContent = `Validation pour ${targetClass}…`;
  showBrokenRoom(null);
  try {
    const response = await fetch('/tester', {
      method: 'POST', headers: {'Content-Type': 'application/json'},
      body: JSON.stringify({classe: targetClass, ascii: ascii.value,
        ouvertures: ascii.value === ascii.defaultValue ? [...openings.values()] : []})
    });
    const result = await response.json();
    if (!response.ok) throw new Error(result.error);
    show(result.page);
    status.textContent = `Plan accepté pour ${targetClass}.`;
  } catch (error) {
    status.textContent = `Test échoué pour ${targetClass}. ${error.message}`;
    const invalid = error.message.match(/la pièce « ([A-Z]) » n'est pas un rectangle/);
    if (invalid && ascii.value === ascii.defaultValue && rooms.has(invalid[1])) {
      showBrokenRoom(invalid[1]);
      status.textContent += `\nPièce ${invalid[1]} · ${rooms.get(invalid[1]).id}`;
    }
  } finally {
    for (const control of [tester, charger, vierge, classe, ascii]) control.disabled = false;
  }
};
fetch('/classes').then(response => response.json()).then(data => {
  classes = data;
  for (const name of Object.keys(classes)) classe.add(new Option(name, name));
  listCategories();
  if (classe.options.length) {
    tester.disabled = false;
  }
}).catch(error => { status.textContent = error.message; });
</script>
</html>
"""


def class_examples(plans):
    examples = {}
    for name, (hull, built) in sorted(plans.items()):
        try:
            ascii_plan = plan.draw(built)
        except plan.Refusal:
            ascii_plan = None
        examples[name] = {
            "ascii": ascii_plan,
            "hull": hull,
            "categories": sorted({piece["categorie"] for piece in built["pieces"] if "categorie" in piece}),
            "page": plan.page({name: (hull, built)}),
        }
    return examples


def add_openings(draft, openings):
    """Convertir les arêtes du damier en portes sur les cloisons communes."""
    if not isinstance(openings, list):
        raise ValueError("Liste d’ouvertures attendue.")

    def owner(x, y):
        for piece in draft["pieces"]:
            px, py, width, height = piece["rect"]
            if px <= x < px + width and py <= y < py + height:
                return piece["id"]
        return None

    for edge in openings:
        if not isinstance(edge, list) or len(edge) != 2 or any(
            not isinstance(cell, list) or len(cell) != 2
            or any(type(value) is not int or value < 0 for value in cell)
            for cell in edge
        ):
            raise ValueError("Coordonnées de porte invalides.")
        (ax, ay), (bx, by) = edge
        first, second = owner(ax, ay), owner(bx, by)
        if abs(ax - bx) + abs(ay - by) != 1 or not first or not second or first == second:
            raise ValueError(
                f"Porte entre les cases ({ax + 1}, {ay + 1}) et ({bx + 1}, {by + 1}) "
                "sans cloison commune. Replace-la ou retire-la."
            )
        door = {"entre": sorted([first, second]), "rect": [max(ax, bx), max(ay, by), 1, 1]}
        if not any(
            sorted(existing["entre"]) == door["entre"] and existing["rect"] == door["rect"]
            for existing in draft["portes"]
        ):
            draft["portes"].append(door)


def draft_issues(draft, reference):
    """Expliquer les exigences de la classe avant d'appeler le moteur."""
    pieces = draft["pieces"]
    counts = Counter(piece["genre"] for piece in pieces)
    expected_bays = sum(piece["genre"] == "module_bay" for piece in reference["pieces"])
    expected_systems = {piece["categorie"] for piece in reference["pieces"] if "categorie" in piece}
    systems = Counter(piece.get("categorie") for piece in pieces if piece["genre"] == "system_room")
    issues = []
    if counts["bridge"] != 1:
        issues.append(f"Passerelle : une attendue, {counts['bridge']} sur le plan.")
    if not counts["corridor"]:
        issues.append("Couloir : ajoute au moins un couloir.")
    if counts["module_bay"] != expected_bays:
        issues.append(f"Emplacements de module : {expected_bays} attendu(s), {counts['module_bay']} sur le plan.")
    if missing := sorted(expected_systems - systems.keys()):
        issues.append("Salles de système manquantes : " + ", ".join(missing) + ".")
    if extra := sorted(str(category) for category in systems.keys() - expected_systems):
        issues.append("Salles de système hors de cette classe : " + ", ".join(extra) + ".")
    if duplicates := sorted(str(category) for category, count in systems.items() if count > 1):
        issues.append("Salles de système en double : " + ", ".join(duplicates) + ".")
    served = {name for door in draft["portes"] for name in door["entre"]}
    if unserved := sorted(piece["id"] for piece in pieces if piece["id"] not in served):
        issues.append("Pièces sans porte intérieure : " + ", ".join(unserved) + ".")
    return issues


def handler_for(plans):
    examples = class_examples(plans)

    class Atelier(BaseHTTPRequestHandler):
        def reply(self, status, content, mime="application/json"):
            body = content.encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", f"{mime}; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if self.path == "/":
                self.reply(200, PAGE, "text/html")
            elif self.path == "/classes":
                self.reply(200, json.dumps(examples))
            else:
                self.send_error(404)

        def do_POST(self):
            if self.path != "/tester":
                self.send_error(404)
                return
            try:
                length = int(self.headers.get("Content-Length", "0"))
                if self.headers.get_content_type() != "application/json" or not 0 < length <= 256 * 1024:
                    raise ValueError("Requête JSON invalide ou trop volumineuse.")
                payload = json.loads(self.rfile.read(length))
                if not isinstance(payload, dict):
                    raise ValueError("Un objet JSON est attendu.")
                name, source = payload.get("classe"), payload.get("ascii")
                if not isinstance(name, str) or name not in plans or not isinstance(source, str):
                    raise ValueError("Une classe connue et un plan ASCII sont attendus.")
                draft = plan.parse(source)
                add_openings(draft, payload.get("ouvertures", []))
                hull, reference = plans[name]
                if issues := draft_issues(draft, reference):
                    raise ValueError(f"Plan incomplet pour {name}.\n" + "\n".join(issues))
                built = plan.try_plan(plan.ROOT, name, draft)
                self.reply(200, json.dumps({"page": plan.page({name: (hull, built)})}))
            except (ValueError, plan.FormatError, plan.Refusal) as error:
                self.reply(400, json.dumps({"error": str(error)}))
            except OSError as error:
                self.reply(500, json.dumps({"error": str(error)}))

    return Atelier


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    try:
        handler = handler_for(plan.engine(plan.ROOT))
        with HTTPServer(("127.0.0.1", args.port), handler) as server:
            print(f"Atelier des plans sur http://127.0.0.1:{server.server_port}/", flush=True)
            server.serve_forever()
    except KeyboardInterrupt:
        return 0
    except (OSError, plan.Refusal) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
