const jsonCache = new Map();

async function readJson(url, cached = false) {
  if (cached && jsonCache.has(url)) return jsonCache.get(url);
  const response = await fetch(url, { headers: { Accept: "application/json" } });
  const result = { status: response.status, data: await response.json() };
  if (cached && result.status === 200) jsonCache.set(url, result);
  return result;
}

function unavailable(data) {
  return data && data.status === "unavailable";
}

function esc(value) {
  return String(value ?? "—").replace(/[&<>"']/g, char => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
  }[char]));
}

function showStatus(node, data) {
  if (unavailable(data)) {
    node.className = "status-card unavailable";
    node.textContent = `Indisponible · ${data.code}`;
    return;
  }
  node.className = "status-card";
  node.textContent = `Tick ${data.tick ?? "—"} · ${formatWorldTime(data.time)}`;
}

function formatWorldTime(time) {
  if (!time) return "Temps simulé —";
  const days = Number(time.world_time_days) || 0;
  const hours = Number(time.world_time_hours) || 0;
  const minutes = Number(time.world_time_minutes) || 0;
  return `Monde J+${days} ${String(hours).padStart(2, "0")}h${String(minutes).padStart(2, "0")} · 1 tick = ${time.real_seconds_per_tick}s réelles`;
}

function formatContractTick(tick) {
  if (tick === null || tick === undefined) return "—";
  const totalHours = Math.floor(Number(tick) / 60);
  return `J+${Math.floor(totalHours / 24)} ${String(totalHours % 24).padStart(2, "0")}h`;
}

function goodLabel(labels, code) {
  const id = labels.get(String(code));
  if (!id) return `Bien #${code}`;
  return id.replaceAll("_", " ").replace(/^\w/, letter => letter.toUpperCase());
}

const dashboardState = {
  filter: "",
  sort: "name",
  labels: new Map(),
  loading: false,
};

const contractStatuses = [
  ["available", "Disponibles", "var(--accent)"],
  ["attributed", "Attribués", "var(--warn)"],
  ["transit", "En transit", "#8ab4f8"],
  ["delivered", "Livrés", "#b58cff"],
  ["expired", "Expirés", "#ef8f8f"],
];

function option(value, label) {
  return `<option value="${esc(value)}">${esc(label)}</option>`;
}

function drawChart(node, points, lines, empty = "Pas encore assez d'historique.") {
  if (!node) return;
  if (!points.length) {
    node.innerHTML = `<p class="muted chart-empty">${empty}</p>`;
    return;
  }
  const width = 720;
  const height = 220;
  const pad = { top: 16, right: 18, bottom: 30, left: 42 };
  const values = lines.flatMap(line => points.map(point => Number(point[line.key]) || 0));
  const min = Math.min(0, ...values);
  const max = Math.max(1, ...values);
  const x = index => pad.left + index * (width - pad.left - pad.right) / Math.max(1, points.length - 1);
  const y = value => height - pad.bottom - (value - min) * (height - pad.top - pad.bottom) / (max - min);
  const path = line => points.map((point, index) =>
    `${index ? "L" : "M"}${x(index).toFixed(1)},${y(Number(point[line.key]) || 0).toFixed(1)}`
  ).join(" ");
  const ticks = [min, (min + max) / 2, max];
  node.innerHTML = `<svg viewBox="0 0 ${width} ${height}" role="img">
    ${ticks.map(value => `<line class="chart-gridline" x1="${pad.left}" x2="${width - pad.right}" y1="${y(value)}" y2="${y(value)}"></line>
      <text class="chart-axis" x="${pad.left - 7}" y="${y(value) + 4}" text-anchor="end">${Math.round(value).toLocaleString("fr-FR")}</text>`).join("")}
    ${lines.map(line => `<path class="chart-line" style="--line-color:${line.color}" d="${path(line)}"></path>
      ${points.map((point, index) => `<circle class="chart-point" style="--line-color:${line.color}" cx="${x(index)}" cy="${y(Number(point[line.key]) || 0)}" r="3"></circle>`).join("")}`).join("")}
    <text class="chart-axis" x="${pad.left}" y="${height - 7}">t${esc(points[0].tick)}</text>
    <text class="chart-axis" x="${width - pad.right}" y="${height - 7}" text-anchor="end">t${esc(points.at(-1).tick)}</text>
  </svg>`;
}

function withInitialPoint(points) {
  if (points.length !== 1 || points[0].opening_stock === undefined || points[0].tick === 0) {
    return points;
  }
  const first = points[0];
  return [{
    tick: 0,
    stock: first.opening_stock,
    price: first.price,
    production: 0,
    demand: 0,
    consumption: 0,
  }, ...points];
}

function renderMarketTrend(history, projections) {
  const rows = history.market || [];
  const stations = [...new Set(rows.map(row => String(row.station)))];
  const stationSelect = document.querySelector("#trend-station");
  const goodSelect = document.querySelector("#trend-good");
  if (!stationSelect || !goodSelect) return;
  const previousStation = stationSelect.value;
  const previousGood = goodSelect.value;
  stationSelect.innerHTML = stations.map(station => option(station, `Station ${station}`)).join("");
  const station = stations.includes(previousStation) ? previousStation : stations[0];
  stationSelect.value = station || "";
  const goods = [...new Set(rows.filter(row => String(row.station) === station).map(row => String(row.good)))];
  goodSelect.innerHTML = goods.map(good => option(good, goodLabel(dashboardState.labels, good))).join("");
  const good = goods.includes(previousGood) ? previousGood : goods[0];
  goodSelect.value = good || "";
  const points = withInitialPoint(rows
    .filter(row => String(row.station) === station && String(row.good) === good)
    .map(row => ({...row, production: row.produced, consumption: row.consumed})));
  document.querySelector("#market-trend-label").textContent =
    station && good ? `Station ${station} · ${goodLabel(dashboardState.labels, good)}` : "historique indisponible";
  drawChart(document.querySelector("#market-chart"), points, [
    {key: "stock", color: "var(--accent)"},
    {key: "production", color: "var(--warn)"},
    {key: "consumption", color: "#8ab4f8"},
  ]);
  document.querySelector("#market-chart-legend").innerHTML = [
    ["Stock", "var(--accent)"], ["Production", "var(--warn)"], ["Consommation", "#8ab4f8"],
  ].map(([label, color]) => `<span><i style="background:${color}"></i>${label}</span>`).join("");
}

function renderContractTrend(history, currentContracts) {
  const points = history.contracts || [];
  const countsByStatus = new Map(contractStatuses.map(([key]) => [key, 0]));
  for (const contract of currentContracts) {
    const status = String(contract.status || "").toLowerCase();
    const key = status === "accepted" ? "attributed"
      : status === "completed" ? "delivered"
      : status === "expired" ? "expired"
      : status === "available" ? "available"
      : null;
    if (key) countsByStatus.set(key, countsByStatus.get(key) + 1);
  }
  const counts = contractStatuses.map(([key]) => [key, countsByStatus.get(key) || 0]);
  document.querySelector("#contract-trend-label").textContent =
    `${currentContracts.length} contrats exposés`;
  drawChart(document.querySelector("#contract-chart"), points.map(point => ({
    tick: point.tick,
    ...point.counts,
  })), contractStatuses.map(([key, , color]) => ({key, color})));
  document.querySelector("#contract-statuses").innerHTML = contractStatuses.map(([key, label, color]) =>
    `<span><i style="background:${color}"></i><strong>${counts.find(item => item[0] === key)?.[1] || 0}</strong> ${label}</span>`
  ).join("");
}

function contractStatus(status) {
  const value = String(status || "").toLowerCase();
  return {accepted: "attributed", completed: "delivered"}[value] || value || "indisponible";
}

const contractViewState = {filter: "", status: "", good: "", sort: "contract"};

function renderContractRows(contracts, labels) {
  const filter = contractViewState.filter;
  const needle = filter.trim().toLocaleLowerCase();
  const visible = contracts.filter(contract => [
    contract.contract, contract.offer_station, contract.destination, contract.good,
    contract.status, goodLabel(labels, contract.good),
  ].join(" ").toLocaleLowerCase().includes(needle)
    && (!contractViewState.status || contractStatus(contract.status) === contractViewState.status)
    && (!contractViewState.good || String(contract.good) === contractViewState.good));
  const value = contract => {
    if (contractViewState.sort === "status") return contractStatus(contract.status);
    if (contractViewState.sort === "good") return goodLabel(labels, contract.good);
    if (contractViewState.sort === "deadline") return Number(contract.acceptance_deadline ?? Number.MAX_SAFE_INTEGER);
    return Number(contract.contract ?? Number.MAX_SAFE_INTEGER);
  };
  visible.sort((left, right) => {
    const difference = typeof value(left) === "number" && typeof value(right) === "number"
      ? value(left) - value(right)
      : String(value(left)).localeCompare(String(value(right)), "fr");
    return difference || Number(left.contract || 0) - Number(right.contract || 0);
  });
  document.querySelector("#contract-count").textContent =
    `${visible.length} / ${contracts.length}`;
  document.querySelector("#contract-table").innerHTML = visible.map(contract => {
    const status = contractStatus(contract.status);
    const candidates = (contract.candidate_vessels || []).join(", ") || "—";
    return `<tr>
      <td><strong>#${esc(contract.contract)}</strong><small class="table-muted">candidats : ${esc(candidates)}</small></td>
      <td><a href="/stations/${encodeURIComponent(contract.offer_station)}">#${esc(contract.offer_station)}</a>
        <span class="route-arrow">→</span><a href="/stations/${encodeURIComponent(contract.destination)}">#${esc(contract.destination)}</a></td>
      <td>${esc(goodLabel(labels, contract.good))}<small class="table-muted">${esc(contract.quantity)} unités · paiement ${esc(contract.payment)}</small></td>
      <td><span class="contract-status contract-${esc(status)}">${esc(status)}</span></td>
      <td>attribution ${formatContractTick(contract.acceptance_deadline)}<small class="table-muted">expiration ${formatContractTick(contract.expires_at)}</small></td>
      <td>${esc((contract.attempts || []).length)} tentative(s)<small class="table-muted">prochaine ${formatContractTick((contract.attribution_refusals || []).at(-1)?.next_attempt_at)}</small></td>
    </tr>`;
  }).join("") || `<tr><td colspan="6" class="muted">Aucun contrat correspondant.</td></tr>`;
}

async function loadContracts() {
  const response = await readJson("/api/sections/contracts");
  const catalogue = await readJson("/api/catalogue/goods", true);
  const statusNode = document.querySelector("#contracts-status");
  if (!statusNode) return;
  showStatus(statusNode, response.data);
  if (unavailable(response.data)) return;
  const data = response.data;
  const labels = new Map((catalogue.data.goods || []).map(good => [String(good.code), good.id]));
  const diagnostics = new Map((data.contract_diagnostics || [])
    .map(contract => [String(contract.contract), contract]));
  const contracts = (data.contracts || []).map(contract => ({
    ...contract, ...(diagnostics.get(String(contract.contract)) || {}),
  }));
  const counts = new Map(contractStatuses.map(([key]) => [key, 0]));
  contracts.forEach(contract => {
    const status = contractStatus(contract.status);
    if (counts.has(status)) counts.set(status, counts.get(status) + 1);
  });
  document.querySelector("#contracts-tick").textContent = `Tick ${data.tick ?? "—"}`;
  document.querySelector("#contract-metrics").innerHTML = [
    ["Exposés", contracts.length, "contrats dans la projection courante"],
    ["En transit", counts.get("transit") || 0, "transport programmé"],
    ["Livrés", counts.get("delivered") || 0, "livraisons terminées"],
    ["Refus publication", (data.publication_refusals || []).length, "décisions différées"],
  ].map(([label, value, detail]) =>
    `<article class="kpi"><span>${label}</span><strong>${esc(value)}</strong><small>${detail}</small></article>`
  ).join("");
  const history = data.history || [];
  const renderContractHistory = () => {
    const selectedGood = contractViewState.good;
    const selectedContracts = selectedGood
      ? contracts.filter(contract => String(contract.good) === selectedGood)
      : contracts;
    const currentCounts = Object.fromEntries(contractStatuses.map(([key]) => [
      key, selectedContracts.filter(contract => contractStatus(contract.status) === key).length,
    ]));
    const chartHistory = history.length
      ? history.map(point => ({
        tick: point.tick,
        counts: selectedGood ? point.by_good?.[selectedGood] || {} : point.counts,
      }))
      : [{tick: data.tick, counts: currentCounts}];
    drawChart(document.querySelector("#contract-history-chart"), chartHistory.map(point => ({
      tick: point.tick, ...point.counts,
    })), contractStatuses.map(([key, , color]) => ({key, color})),
    history.length ? "Aucun changement de statut exposé." : "Historique indisponible : point courant seulement.");
    document.querySelector("#contract-history-count").textContent =
      history.length ? `${history.length} mesures` : "historique indisponible";
  };
  renderContractHistory();
  document.querySelector("#contract-history-legend").innerHTML = contractStatuses.map(([, label, color]) =>
    `<span><i style="background:${color}"></i>${label}</span>`).join("");
  const refusals = data.publication_refusals || [];
  document.querySelector("#publication-refusal-count").textContent = `${refusals.length} événement(s)`;
  document.querySelector("#publication-refusals").innerHTML = refusals.map(refusal =>
    `<div class="event-row"><strong>t${esc(refusal.tick)}</strong><span>${esc(refusal.good)} → ${esc(refusal.destination)}</span><code>${esc(refusal.reason)}</code></div>`
  ).join("") || `<p class="muted">Aucun refus exposé.</p>`;
  document.querySelector("#contract-events").innerHTML = (data.events || []).map(event =>
    `<div class="event-row"><strong>t${esc(event.tick)}</strong><span>${esc(event.type)}</span><code>${esc(event.id)}</code></div>`
  ).join("") || `<p class="muted">Aucun événement de contrat exposé.</p>`;
  const filter = document.querySelector("#contract-filter");
  const goodFilter = document.querySelector("#contract-good-filter");
  goodFilter.innerHTML = `<option value="">Toutes</option>${
    [...new Set(contracts.map(contract => String(contract.good)))].sort()
      .map(good => `<option value="${esc(good)}">${esc(goodLabel(labels, good))}</option>`).join("")
  }`;
  filter.value = contractViewState.filter;
  document.querySelector("#contract-status-filter").value = contractViewState.status;
  goodFilter.value = contractViewState.good;
  document.querySelector("#contract-sort").value = contractViewState.sort;
  renderContractRows(contracts, labels);
  if (!filter.dataset.bound) {
    filter.oninput = () => {
      contractViewState.filter = filter.value;
      renderContractRows(contracts, labels);
    };
    document.querySelector("#contract-status-filter").onchange = event => {
      contractViewState.status = event.target.value;
      renderContractRows(contracts, labels);
    };
    goodFilter.onchange = event => {
      contractViewState.good = event.target.value;
      renderContractRows(contracts, labels);
      renderContractHistory();
    };
    document.querySelector("#contract-sort").onchange = event => {
      contractViewState.sort = event.target.value;
      renderContractRows(contracts, labels);
    };
    document.querySelector("#contracts-refresh").onclick = loadContracts;
    filter.dataset.bound = "true";
  }
}

async function loadHome() {
  if (dashboardState.loading) return;
  dashboardState.loading = true;
  try {
    const [world, stations, catalogue] = await Promise.all([
      readJson("/api/world"), readJson("/api/stations", true), readJson("/api/catalogue/goods", true),
    ]);
    if (window.SILLAGE_STATION_ID) return;
    showStatus(document.querySelector("#world-status"), world.data);
    if (unavailable(world.data) || unavailable(stations.data)) return;
    dashboardState.labels = new Map((catalogue.data.goods || []).map(good => [String(good.code), good.id]));
    document.querySelector("#time-state").textContent = `Tick ${world.data.tick ?? "—"}`;
    document.querySelector("#world-time-detail").textContent = formatWorldTime(world.data.time);
    const projections = world.data.projections || [];
    const knownStations = stations.data.stations || [];
    const byPlace = new Map(projections.map(item => [String(item.place), item]));
    const market = projections.flatMap(item => (item.market || []).map(line => ({...line, place: item.place})));
    const diagnostics = new Map(
      (world.data.history?.contract_diagnostics || [])
        .map(item => [String(item.contract), item])
    );
    const contracts = [...new Map(
      projections.flatMap(item => (item.delivery || []).map(contract => [
        String(contract.contract),
        {
          ...contract,
          ...diagnostics.get(String(contract.contract)),
          offer_station: item.place,
        },
      ]))
    ).values()];
    const residents = projections.reduce((sum, item) => sum + (Number(item.residents) || 0), 0);
    const latestStatuses = world.data.history?.contracts?.at(-1)?.counts || {};
    window.dashboardHistory = world.data.history || {};
    document.querySelector("#world-metrics").innerHTML = [
      `<article class="kpi"><span>Implantations</span><strong>${knownStations.length}</strong><small>stations et bases</small></article>`,
      `<article class="kpi"><span>Population</span><strong>${residents.toLocaleString("fr-FR")}</strong><small>résidents projetés</small></article>`,
      `<article class="kpi"><span>Lignes de marché</span><strong>${market.length}</strong><small>état courant</small></article>`,
      `<article class="kpi"><span>Contrats exposés</span><strong>${contracts.length}</strong><small>${latestStatuses.transit || 0} en transit · ${latestStatuses.delivered || 0} livrés</small></article>`
    ].join("");
    renderMarketTrend(world.data.history || {}, projections);
    renderContractTrend(world.data.history || {}, contracts);
    renderStations(knownStations, byPlace, dashboardState.filter);
    renderExchanges(contracts, dashboardState.labels);
    renderMarket(market, dashboardState.labels);
    document.querySelector("#event-list").innerHTML = (world.data.events || []).slice(0, 12).map(event =>
      `<div class="event-row"><strong>t${esc(event.tick)}</strong><span>${esc(event.type)}</span><code>${esc(event.id)}</code></div>`
    ).join("") || "<p class=\"muted\">Aucun événement exposé.</p>";
    bindDashboardControls(knownStations, byPlace);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    document.querySelector("#event-list").innerHTML =
      `<p class="unavailable">Chargement impossible · ${esc(message)}</p>`;
    document.querySelector("#world-status").textContent = `Erreur · ${message}`;
  } finally {
    dashboardState.loading = false;
  }
}

async function advanceTime(ticks) {
  const buttons = [...document.querySelectorAll(".time-advance")];
  buttons.forEach(button => { button.disabled = true; });
  const state = document.querySelector("#time-command-state");
  if (state) state.textContent = `Avance de ${ticks.toLocaleString("fr-FR")} ticks…`;
  try {
    const response = await fetch("/api/control/time", {
      method: "POST",
      headers: {"Accept": "application/json", "Content-Type": "application/json"},
      body: JSON.stringify({action: "advance", ticks}),
    });
    const data = await response.json();
    if (!response.ok || data.status === "error" || data.status === "unavailable") {
      throw new Error(data.code || "avance refusée");
    }
    if (state) state.textContent = `Monde avancé jusqu'au tick ${data.tick}`;
    await loadHome();
  } catch (error) {
    if (state) state.textContent = `Avance impossible · ${error.message}`;
  } finally {
    buttons.forEach(button => { button.disabled = false; });
  }
}

async function setTimePaused(action) {
  const buttons = [...document.querySelectorAll(".time-advance, #time-pause, #time-resume")];
  buttons.forEach(button => { button.disabled = true; });
  const state = document.querySelector("#time-command-state");
  try {
    const response = await fetch("/api/control/time", {
      method: "POST",
      headers: {"Accept": "application/json", "Content-Type": "application/json"},
      body: JSON.stringify({action}),
    });
    const data = await response.json();
    if (!response.ok || data.status === "error" || data.status === "unavailable") {
      throw new Error(data.code || "commande refusée");
    }
    if (state) state.textContent = action === "pause" ? "Monde en pause." : "Monde repris.";
    await loadHome();
  } catch (error) {
    if (state) state.textContent = `Commande impossible · ${error.message}`;
  } finally {
    buttons.forEach(button => { button.disabled = false; });
  }
}

function bindDashboardControls(stations, byPlace) {
  const filter = document.querySelector("#station-filter");
  const sort = document.querySelector("#station-sort");
  if (!filter.dataset.bound) {
    filter.value = dashboardState.filter;
    sort.value = dashboardState.sort;
    filter.oninput = event => {
      dashboardState.filter = event.target.value;
      renderStations(stations, byPlace, dashboardState.filter);
    };
    sort.onchange = event => {
      dashboardState.sort = event.target.value;
      renderStations(stations, byPlace, dashboardState.filter);
    };
    document.querySelector("#refresh-now").onclick = loadHome;
    for (const button of document.querySelectorAll(".time-advance")) {
      button.onclick = () => advanceTime(Number(button.dataset.advance));
    }
    document.querySelector("#time-pause").onclick = () => setTimePaused("pause");
    document.querySelector("#time-resume").onclick = () => setTimePaused("resume");
    document.querySelector("#trend-station").onchange = () => renderMarketTrend({market: window.dashboardHistory?.market || []}, []);
    document.querySelector("#trend-good").onchange = () => renderMarketTrend({market: window.dashboardHistory?.market || []}, []);
    document.querySelector("#auto-refresh").onchange = event => {
      document.querySelector(".live-dot").classList.toggle("paused", !event.target.checked);
    };
    filter.dataset.bound = "true";
  }
  window.dashboardHistory = window.dashboardHistory || {};
}

function renderStations(stations, byPlace, filter) {
  const needle = filter.trim().toLocaleLowerCase();
  const visible = stations.filter(station =>
    `${station.id} ${station.name || ""}`.toLocaleLowerCase().includes(needle)
  ).sort((left, right) => {
    const projectionLeft = byPlace.get(String(left.id)) || {};
    const projectionRight = byPlace.get(String(right.id)) || {};
    const value = key => key === "name"
      ? String(left.name || left.id).localeCompare(String(right.name || right.id), "fr")
      : Number((projectionLeft[key] || []).length ?? projectionLeft[key] ?? 0)
        - Number((projectionRight[key] || []).length ?? projectionRight[key] ?? 0);
    return dashboardState.sort === "name"
      ? value("name")
      : value(dashboardState.sort) || value("name");
  });
  document.querySelector("#station-count").textContent = `${visible.length} / ${stations.length}`;
  document.querySelector("#station-table").innerHTML = visible.map(station => {
    const projection = byPlace.get(String(station.id)) || {};
    return `<tr>
      <td><a class="station-link" href="/stations/${encodeURIComponent(station.id)}"><strong>${esc(station.name || station.id)}</strong><small>#${esc(station.id)}</small></a></td>
      <td>${esc(projection.residents)}</td><td>${(projection.market || []).length}</td>
      <td>${(projection.delivery || []).length}</td><td><a class="open-link" href="/stations/${encodeURIComponent(station.id)}">Ouvrir →</a></td>
    </tr>`;
  }).join("") || `<tr><td colspan="5" class="muted">Aucune station correspondante.</td></tr>`;
}

function renderExchanges(contracts, labels) {
  document.querySelector("#exchange-count").textContent = `${contracts.length} contrat(s)`;
  document.querySelector("#exchange-map").innerHTML = contracts.map(contract =>
    `<div class="exchange-edge"><a href="/stations/${encodeURIComponent(contract.offer_station)}">Station ${esc(contract.offer_station)}</a><span class="edge-arrow">→</span><a href="/stations/${encodeURIComponent(contract.destination)}">Station ${esc(contract.destination)}</a><small>${esc(goodLabel(labels, contract.good))} · ${esc(contract.quantity)} unités · ${esc(contract.status)} · attribution ${formatContractTick(contract.acceptance_deadline)} · expiration ${formatContractTick(contract.expires_at)} · tentatives ${(contract.attempts || []).length} · prochaine ${formatContractTick((contract.attribution_refusals || []).at(-1)?.next_attempt_at)}</small></div>`
  ).join("") || `<p class="unavailable">Aucun échange exposé par Rust.</p>`;
}

function renderMarket(market, labels) {
  document.querySelector("#market-count").textContent = `${market.length} ligne(s)`;
  document.querySelector("#market-table").innerHTML = market.map(line =>
    `<tr><td><a href="/stations/${encodeURIComponent(line.place)}">#${esc(line.place)}</a></td><td>${esc(goodLabel(labels, line.good))}</td><td>${esc(line.stock)}</td><td>${esc(line.price)}</td><td>${esc(line.production)}</td><td>${esc(line.reference_demand)}</td></tr>`
  ).join("") || `<tr><td colspan="6" class="muted">Aucune ligne de marché exposée.</td></tr>`;
}

function renderTable(title, columns, rows) {
  if (!rows || rows.length === 0) return `<div class="metric"><h3>${title}</h3><p class="muted">Aucune donnée.</p></div>`;
  return `<div class="metric"><h3>${title}</h3><table><thead><tr>${columns.map(c => `<th>${c}</th>`).join("")}</tr></thead><tbody>${rows.map(row => `<tr>${row.map(value => `<td>${value ?? "—"}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`;
}

let stationRequest = null;

function loadStation() {
  if (stationRequest) return stationRequest;
  stationRequest = loadStationData().finally(() => {
    stationRequest = null;
  });
  return stationRequest;
}

async function loadStationData() {
  const response = await readJson(`/api/stations/${encodeURIComponent(window.SILLAGE_STATION_ID)}`);
  const catalogue = await readJson("/api/catalogue/goods", true);
  if (!window.SILLAGE_STATION_ID) return;
  const data = response.data;
  showStatus(document.querySelector("#station-status"), data);
  if (unavailable(data)) {
    document.querySelector("#station-title").textContent = "Station indisponible";
    document.querySelector("#station-content").innerHTML = `<div class="metric unavailable">${data.code}</div>`;
    return;
  }
  document.querySelector("#station-title").textContent = data.name || data.place;
  document.querySelector("#station-subtitle").textContent =
    `Lieu ${data.place} · ${formatWorldTime(data.time)} · rattachement ${data.authority ?? "indisponible"}`;
  const market = data.market || [];
  const labels = new Map((catalogue.data.goods || []).map(good => [String(good.code), good.id]));
  const delivery = data.delivery || [];
  const stationHistory = data.history?.market || [];
  const historyGoods = [...new Set(stationHistory.map(point => String(point.good)))];
  const selectedGood = historyGoods[0] || String(market[0]?.good || "");
  const stationPoints = withInitialPoint(stationHistory
    .filter(point => String(point.good) === selectedGood)
    .map(point => ({...point, production: point.produced, demand: point.demand})));
  const exchangeRows = delivery.map(contract =>
    `<div class="exchange"><span class="exchange-node">Station ${data.place}</span><span class="exchange-line"></span><span class="exchange-node">Station ${contract.destination}</span><span class="exchange-meta">contrat ${contract.contract} · ${goodLabel(labels, contract.good)} · ${contract.quantity} unités</span></div>`
  ).join("");
  document.querySelector("#station-content").innerHTML = `
    <section class="summary-grid">
      <div class="summary"><strong>${data.residents ?? "—"}</strong><span>résidents</span></div>
      <div class="summary"><strong>${market.length}</strong><span>lignes de marché</span></div>
      <div class="summary"><strong>${delivery.length}</strong><span>contrats</span></div>
      <div class="summary"><strong>${data.situations?.length ?? 0}</strong><span>opportunités</span></div>
    </section>
    <section class="panel station-trend-panel">
      <div class="panel-head"><h2>Évolution économique</h2><span>${stationPoints.length} mesures</span></div>
      <div class="chart-toolbar">
        <label>Bien <select id="station-trend-good">
          ${historyGoods.map(good => option(good, goodLabel(labels, good))).join("")}
        </select></label>
      </div>
      <div id="station-market-chart" class="chart" aria-label="Évolution du stock, du prix, de la production et de la demande"></div>
      <div class="chart-legend">
        <span><i style="background:var(--accent)"></i>Stock</span>
        <span><i style="background:#b58cff"></i>Prix</span>
        <span><i style="background:var(--warn)"></i>Production</span>
        <span><i style="background:#8ab4f8"></i>Demande</span>
      </div>
    </section>
    <section class="dashboard-grid">
      <div class="panel compact-panel">
        <div class="panel-head"><h2>Économie</h2><span>${market.length} biens</span></div>
        ${renderTable("", ["Bien", "Stock", "Prix", "Prod.", "Demande"],
          market.map(line => [goodLabel(labels, line.good), line.stock, line.price, line.production, line.reference_demand]))}
      </div>
      <div class="panel compact-panel">
        <div class="panel-head"><h2>Échanges</h2><span>${delivery.length} contrats</span></div>
        <div class="exchange-map">${exchangeRows || '<p class="unavailable">Aucun échange exposé par Rust.</p>'}</div>
      </div>
    </section>`;
  drawChart(document.querySelector("#station-market-chart"), stationPoints, [
    {key: "stock", color: "var(--accent)"},
    {key: "price", color: "#b58cff"},
    {key: "production", color: "var(--warn)"},
    {key: "demand", color: "#8ab4f8"},
  ]);
  const goodSelect = document.querySelector("#station-trend-good");
  if (goodSelect) {
    goodSelect.value = selectedGood;
    goodSelect.onchange = event => {
      const points = stationHistory
        .filter(point => String(point.good) === event.target.value)
        .map(point => ({...point, production: point.produced, demand: point.demand}));
      drawChart(document.querySelector("#station-market-chart"), withInitialPoint(points), [
        {key: "stock", color: "var(--accent)"},
        {key: "price", color: "#b58cff"},
        {key: "production", color: "var(--warn)"},
        {key: "demand", color: "#8ab4f8"},
      ]);
    };
  }
}

async function navigate(path, replace = false) {
  const response = await fetch(path, {headers: {Accept: "text/html", "X-Requested-With": "fetch"}});
  if (!response.ok) {
    window.location.assign(path);
    return;
  }
  const html = await response.text();
  const parsed = new DOMParser().parseFromString(html, "text/html");
  const main = parsed.querySelector("main");
  if (!main) {
    window.location.assign(path);
    return;
  }
  document.querySelector("main").replaceChildren(...main.childNodes);
  const match = path.match(/^\/stations\/([^/?#]+)/);
  window.SILLAGE_STATION_ID = match ? decodeURIComponent(match[1]) : undefined;
  window.SILLAGE_CONTRACTS = path === "/contracts";
  if (replace) history.replaceState({}, "", path);
  else history.pushState({}, "", path);
  bindNavigation();
  if (window.SILLAGE_CONTRACTS) loadContracts();
  else if (window.SILLAGE_STATION_ID) loadStation();
  else loadHome();
}

function bindNavigation() {
  if (document.documentElement.dataset.navigationBound) return;
  document.addEventListener("click", event => {
    const link = event.target.closest("a[href]");
    if (!link || link.origin !== window.location.origin || event.metaKey || event.ctrlKey ||
        event.shiftKey || event.altKey || link.target === "_blank") return;
    const url = new URL(link.href);
    if (url.pathname === "/" || url.pathname === "/stations" ||
        url.pathname === "/contracts" || url.pathname.startsWith("/stations/")) {
      event.preventDefault();
      navigate(`${url.pathname}${url.search}`);
    }
  });
  window.addEventListener("popstate", () => navigate(window.location.pathname, true));
  document.documentElement.dataset.navigationBound = "true";
}

bindNavigation();
if (window.SILLAGE_CONTRACTS || document.querySelector("#contracts-status")) loadContracts();
else if (window.SILLAGE_STATION_ID) loadStation();
else if (document.querySelector("#world-status")) loadHome();

window.setInterval(() => {
  if (document.querySelector("#auto-refresh")?.checked === false) return;
  if (window.SILLAGE_CONTRACTS || document.querySelector("#contracts-status")) loadContracts();
  else if (window.SILLAGE_STATION_ID) loadStation();
  else if (document.querySelector("#world-status")) loadHome();
}, 2000);
