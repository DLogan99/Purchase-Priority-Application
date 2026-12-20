"use strict";

const byId = id => document.getElementById(id);
const settings = byId("settings");
const form = byId("item-form");
const dialog = byId("item-dialog");
const table = byId("purchases");
const statusLine = byId("status");
const keys = ["name", "necessity", "want", "needed_in", "lead_days", "price", "consequence", "alternative"];
const settingKeys = ["as_of", "necessity_weight", "urgency_weight", "want_weight", "budget"];
let rows = [];
let results = new Map();
let editing = null;
let nextId = 1;
let revision = 0;
let dirty = false;
let loaded = false;
let saving = false;
let request = 0;
let automaticDate = true;
let fileRevision = "0";

function localDate() {
  const date = new Date();
  return [date.getFullYear(), String(date.getMonth() + 1).padStart(2, "0"),
    String(date.getDate()).padStart(2, "0")].join("-");
}

function message(text, error = false) {
  statusLine.textContent = text;
  statusLine.className = error ? "error" : "";
}

function money(cents) {
  if (cents === null || cents === undefined || cents === "") return "—";
  const value = BigInt(cents);
  return "$" + (value / 100n).toString() + "." + (value % 100n).toString().padStart(2, "0");
}

function field(name) { return form.elements.namedItem(name); }

function changed() {
  revision++;
  dirty = true;
  results = new Map();
  byId("balance").textContent = "Calculate to update the budget and ranking.";
  render();
  message("Unsaved changes. Calculate or save locally.");
}

function cell(row, text, className = "") {
  const td = document.createElement("td");
  td.textContent = text;
  td.className = className;
  row.append(td);
  return td;
}

function button(label, action) {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = label;
  element.addEventListener("click", action);
  return element;
}

function render() {
  const fragment = document.createDocumentFragment();
  const ordered = [...rows].sort((a, b) => {
    const ar = results.get(a.id), br = results.get(b.id);
    return ar && br ? ar.order - br.order : 0;
  });
  for (const item of ordered) {
    const result = results.get(item.id);
    const tr = document.createElement("tr");
    cell(tr, item.id);
    cell(tr, item.name);
    cell(tr, item.added);
    cell(tr, item.necessity);
    cell(tr, result?.urgency ?? "—");
    cell(tr, item.want);
    cell(tr, item.price === "" ? "—" : "$" + item.price);
    cell(tr, result?.rank ?? "—");
    cell(tr, result?.score ?? "—", "score");
    const decision = result?.decision;
    const labels = { selected: "Selected", deferred: "Deferred", missing_price: "No price",
      review: "Review", skipped: "Skip", unallocated: "—" };
    let decisionText = labels[decision] ?? "—";
    if (decision === "deferred" && result.shortfall) decisionText += " " + money(result.shortfall);
    cell(tr, decisionText);
    const detail = cell(tr, "", "explanation");
    if (result) {
      const parts = ["N/U/W points " + result.points,
        result.action === "" ? "No deadline" : result.action + " days to action",
        result.age + " days on list"];
      if (result.skipped) parts.push("Skip: no need or want");
      if (result.review) parts.push("Review: consequence needs clarification");
      if (result.balance !== "") parts.push("Balance before " + money(result.balance));
      detail.textContent = parts.join(" · ");
    } else {
      detail.textContent = "—";
    }
    const actions = cell(tr, "");
    actions.append(button("Edit", () => openItem(item)), document.createTextNode(" "),
      button("Remove", () => {
        if (!window.confirm("Remove this item from the register?")) return;
        rows = rows.filter(row => row.id !== item.id);
        changed();
      }));
    fragment.append(tr);
  }
  table.replaceChildren(fragment);
}

function openItem(item = null) {
  editing = item?.id ?? null;
  form.reset();
  form.querySelector("details").open = false;
  const defaults = { name: "", necessity: "3", want: "3", needed_in: "", lead_days: "0",
    price: "", consequence: "0", alternative: "false" };
  const values = item ?? defaults;
  for (const key of keys) field(key).value = values[key] ?? defaults[key];
  byId("dialog-title").textContent = item ? "Edit item" : "Add item";
  byId("commit").textContent = item ? "Save item" : "Add item";
  byId("another").hidden = Boolean(item);
  dialog.showModal();
  field("name").focus();
}

form.addEventListener("submit", event => {
  event.preventDefault();
  const values = Object.fromEntries(keys.map(key => [key, field(key).value.trim()]));
  if (!values.name) {
    field("name").setCustomValidity("Enter an item name.");
    field("name").reportValidity();
    return;
  }
  const addNext = event.submitter?.value === "another" && editing === null;
  if (editing !== null) {
    const index = rows.findIndex(row => row.id === editing);
    if (index < 0) return;
    rows[index] = { ...rows[index], ...values };
  } else {
    if (nextId > 4294967295 || rows.length >= 10000) {
      message("The register has reached its supported size.", true);
      return;
    }
    rows.push({ ...values, id: String(nextId++), added: localDate() });
  }
  changed();
  if (addNext) {
    form.reset();
    form.querySelector("details").open = false;
    field("necessity").value = "3";
    field("want").value = "3";
    field("name").focus();
  } else {
    dialog.close();
  }
});
field("name").addEventListener("input", () => field("name").setCustomValidity(""));
byId("cancel").addEventListener("click", () => dialog.close());
byId("new").addEventListener("click", () => openItem());
settings.addEventListener("submit", event => event.preventDefault());
settings.addEventListener("input", changed);
byId("as_of").addEventListener("input", () => { automaticDate = false; });
byId("today").addEventListener("click", () => {
  automaticDate = true;
  byId("as_of").value = localDate();
  changed();
});
settings.addEventListener("invalid", event => {
  const details = event.target.closest("details");
  if (details) details.open = true;
}, true);
form.addEventListener("invalid", event => {
  const details = event.target.closest("details");
  if (details) details.open = true;
}, true);

function payload() {
  const data = new URLSearchParams();
  for (const key of settingKeys) data.set(key, byId(key).value);
  data.set("revision", fileRevision);
  data.set("follow_today", String(automaticDate));
  data.set("count", String(rows.length));
  rows.forEach((item, index) => {
    for (const key of ["id", "added", ...keys]) data.set("p" + index + "_" + key, item[key]);
  });
  return data;
}

async function post(path, data) {
  const response = await fetch(path, { method: "POST", body: data });
  const body = await response.text();
  if (!response.ok) throw new Error(body || "Request failed.");
  return new URLSearchParams(body);
}

async function calculate() {
  if (automaticDate) byId("as_of").value = localDate();
  if (!loaded || !settings.reportValidity()) return;
  const current = revision;
  const sequence = ++request;
  message("Calculating…");
  try {
    const response = await post("/rank", payload());
    if (current !== revision || sequence !== request) return;
    const count = Number(response.get("count"));
    if (count !== rows.length) throw new Error("Invalid ranking response.");
    const next = new Map();
    let rank = 0;
    for (let i = 0; i < count; i++) {
      const prefix = "r" + i + "_";
      const get = key => response.get(prefix + key) ?? "";
      const skipped = get("skipped") === "true";
      next.set(get("id"), {
        order: i, rank: skipped ? "Skip" : String(++rank),
        score: skipped ? "—" : get("score"), urgency: get("urgency"),
        decision: get("decision"), balance: get("balance_cents"), shortfall: get("shortfall_cents"),
        action: get("action_days"), age: get("age"), skipped,
        review: get("review") === "true",
        points: [get("necessity_value"), get("urgency_value"), get("want_value")].join(" / ")
      });
    }
    results = next;
    const remaining = response.get("remaining_cents");
    byId("balance").textContent = remaining ? "Budget remaining " + money(remaining) :
      "Enter a budget to select purchases.";
    render();
    message(dirty ? "Ranking updated. Save locally to keep changes." : "Ranking updated.");
  } catch (error) {
    if (current === revision && sequence === request) message(error.message, true);
  }
}

async function save() {
  if (automaticDate) byId("as_of").value = localDate();
  if (!loaded || saving || !settings.reportValidity()) return;
  const current = revision;
  saving = true;
  byId("save").disabled = true;
  message("Saving locally…");
  try {
    const response = await post("/state", payload());
    const next = response.get("revision");
    if (!next || !/^[0-9]+$/.test(next)) throw new Error("Invalid save response. Reload before saving again.");
    fileRevision = next;
    if (current === revision) {
      dirty = false;
      message("Saved locally.");
    } else {
      message("Earlier changes saved. Save again for the latest changes.");
    }
  } catch (error) {
    message(error.message, true);
  } finally {
    saving = false;
    byId("save").disabled = !loaded;
  }
}

async function load() {
  request++;
  settings.inert = true;
  table.inert = true;
  for (const id of ["new", "calculate", "save", "reload"]) byId(id).disabled = true;
  try {
    const response = await fetch("/state");
    const body = await response.text();
    if (!response.ok) throw new Error(body || "Could not load the local register.");
    const data = new URLSearchParams(body);
    for (const key of settingKeys) byId(key).value = data.get(key) ?? "";
    automaticDate = data.get("follow_today") === "true";
    fileRevision = data.get("revision") ?? "0";
    if (automaticDate) byId("as_of").value = localDate();
    const count = Number(data.get("count"));
    if (!Number.isInteger(count) || count < 0 || count > 10000) throw new Error("Invalid saved register.");
    const restored = [];
    for (let i = 0; i < count; i++) {
      const item = {};
      for (const key of ["id", "added", ...keys]) item[key] = data.get("p" + i + "_" + key) ?? "";
      restored.push(item);
    }
    rows = restored;
    nextId = rows.reduce((max, item) => Math.max(max, Number(item.id) + 1), 1);
    loaded = true;
    dirty = false;
    revision++;
    results = new Map();
    render();
    message("Local register loaded.");
    if (rows.length) await calculate();
  } catch (error) {
    message("Could not load the local register. " + error.message, true);
  } finally {
    settings.inert = false;
    table.inert = false;
    for (const id of ["new", "calculate", "save"]) byId(id).disabled = !loaded;
    byId("reload").disabled = false;
  }
}

byId("calculate").addEventListener("click", calculate);
byId("save").addEventListener("click", save);
byId("reload").disabled = false;
byId("reload").addEventListener("click", () => {
  if (saving) return;
  if (dirty && !window.confirm("Discard unsaved changes and reload the saved register?")) return;
  load();
});
window.addEventListener("beforeunload", event => {
  if (dirty) { event.preventDefault(); event.returnValue = ""; }
});
byId("as_of").value = localDate();
load();
