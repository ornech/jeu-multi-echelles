async function readJson(url) {
  const response = await fetch(url, { headers: { Accept: "application/json" } });
  return { status: response.status, data: await response.json() };
}

function unavailable(data) {
  return data && data.status === "unavailable";
}

function showStatus(node, data) {
  if (unavailable(data)) {
    node.className = "status-card unavailable";
    node.textContent = `Indisponible · ${data.code}`;
    return;
  }
  node.className = "status-card";
  node.textContent = `Tick ${data.tick ?? "—"} · données Rust`;
}

async function loadHome() {
  const world = await readJson("/api/world");
  showStatus(document.querySelector("#world-status"), world.data);
  if (!unavailable(world.data)) {
    document.querySelector("#time-state").textContent =
      `tick ${world.data.tick} · ${world.data.paused ? "en pause" : "en cours"}`;
    const projections = world.data.projections || [];
    const market = projections.flatMap(item => item.market || []);
    const contracts = projections.flatMap(item => item.delivery || []);
    document.querySelector("#world-metrics").innerHTML = [
      `<article class="card"><h2>${projections.length}</h2><p>stations projetées</p></article>`,
      `<article class="card"><h2>${market.length}</h2><p>lignes de marché</p></article>`,
      `<article class="card"><h2>${contracts.length}</h2><p>contrats exposés</p></article>`,
      `<article class="card"><h2>${(world.data.events || []).length}</h2><p>derniers événements</p></article>`,
    ].join("");
    document.querySelector("#event-list").innerHTML = (world.data.events || []).slice(0, 20).map(event =>
      `<div><strong>tick ${event.tick}</strong> · ${event.type} · ${event.id}</div>`
    ).join("") || "<p class=\"muted\">Aucun événement exposé.</p>";
  }
  const stations = await readJson("/api/stations");
  const list = document.querySelector("#station-list");
  if (unavailable(stations.data)) {
    list.innerHTML = `<p class="unavailable">Indisponible · ${stations.data.code}</p>`;
  } else {
    const values = stations.data.stations || [];
    const count = document.querySelector("#station-count");
    const render = (filter = "") => {
      const needle = filter.trim().toLocaleLowerCase();
      const visible = values.filter(station =>
        `${station.id} ${station.name || ""}`.toLocaleLowerCase().includes(needle)
      );
      count.textContent = `${visible.length} / ${values.length} station(s) et base(s)`;
      list.innerHTML = visible.map(station =>
        `<a href="/stations/${encodeURIComponent(station.id)}">${station.name || station.id}</a>`
      ).join("") || "<p class=\"muted\">Aucune station ou base correspondante.</p>";
    };
    document.querySelector("#station-filter").addEventListener("input", event => render(event.target.value));
    render();
  }
  for (const card of document.querySelectorAll("[data-section]")) {
    const response = await readJson(`/api/sections/${card.dataset.section}`);
    const state = card.querySelector(".section-state");
    state.textContent = unavailable(response.data)
      ? `Indisponible · ${response.data.code}`
      : `Disponible · tick ${response.data.tick ?? "—"}`;
    state.className = unavailable(response.data) ? "section-state unavailable" : "section-state";
  }
}

function renderTable(title, columns, rows) {
  if (!rows || rows.length === 0) return `<div class="metric"><h3>${title}</h3><p class="muted">Aucune donnée.</p></div>`;
  return `<div class="metric"><h3>${title}</h3><table><thead><tr>${columns.map(c => `<th>${c}</th>`).join("")}</tr></thead><tbody>${rows.map(row => `<tr>${row.map(value => `<td>${value ?? "—"}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`;
}

async function loadStation() {
  const response = await readJson(`/api/stations/${encodeURIComponent(window.SILLAGE_STATION_ID)}`);
  const data = response.data;
  showStatus(document.querySelector("#station-status"), data);
  if (unavailable(data)) {
    document.querySelector("#station-title").textContent = "Station indisponible";
    document.querySelector("#station-content").innerHTML = `<div class="metric unavailable">${data.code}</div>`;
    return;
  }
  document.querySelector("#station-title").textContent = data.name || data.place;
  document.querySelector("#station-subtitle").textContent = `Lieu ${data.place} · rattachement ${data.authority ?? "indisponible"}`;
  document.querySelector("#station-content").innerHTML = [
    `<div class="metric"><h3>Population</h3><strong>${data.residents ?? "—"}</strong></div>`,
    renderTable("Marché", ["Bien", "Stock", "Prix", "Production", "Consommation"],
      (data.market || []).map(line => [line.good, line.stock, line.price, line.production, line.reference_demand])),
    renderTable("Contrats", ["Contrat", "Bien", "Quantité", "Statut"],
      (data.delivery || []).map(contract => [contract.contract, contract.good, contract.quantity, contract.status])),
  ].join("");
}

if (document.querySelector("#station-list")) loadHome();
if (window.SILLAGE_STATION_ID) loadStation();

document.querySelectorAll("[data-time-action]").forEach(button => {
  button.addEventListener("click", async () => {
    const payload = { action: button.dataset.timeAction };
    if (payload.action === "advance") payload.ticks = Number(button.dataset.ticks);
    const response = await fetch("/api/control/time", {
      method: "POST",
      headers: {"Content-Type": "application/json", "Accept": "application/json"},
      body: JSON.stringify(payload),
    });
    const data = await response.json();
    document.querySelector("#time-state").textContent = data.status === "ok"
      ? `tick ${data.tick} · ${data.paused ? "en pause" : "en cours"}`
      : `Indisponible · ${data.code}`;
    if (response.ok) loadHome();
  });
});

if (document.querySelector("#world-status")) {
  window.setInterval(loadHome, 2000);
}
if (window.SILLAGE_STATION_ID) {
  window.setInterval(loadStation, 2000);
}
