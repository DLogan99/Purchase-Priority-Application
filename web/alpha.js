"use strict";

const settings = document.getElementById("settings");
const entry = document.getElementById("entry");
const purchases = document.getElementById("purchases");
const status = document.getElementById("status");
const calculate = document.getElementById("calculate");
const add = document.getElementById("add");
const keys = ["name", "necessity", "want", "needed_in", "consequence", "alternative", "price"];
const labels = {
  name: "Name", necessity: "Necessity", want: "Want", price: "Price",
  needed_in: "Days from added until needed", consequence: "Delay consequence", alternative: "Adequate alternative"
};
let nextId = 1;
let revision = 0;

function localDate() {
  const today = new Date();
  return [
    today.getFullYear(), String(today.getMonth() + 1).padStart(2, "0"),
    String(today.getDate()).padStart(2, "0")
  ].join("-");
}

const referenceDate = document.getElementById("as_of");
let customReferenceDate = false;
referenceDate.value = localDate();
referenceDate.addEventListener("input", () => { customReferenceDate = true; });

function setStatus(message, error = false) {
  status.textContent = message;
  status.className = error ? "error" : "";
}

function changed() {
  revision++;
  for (const cell of purchases.querySelectorAll("[data-result]")) cell.textContent = "—";
  calculate.disabled = purchases.children.length === 0;
  add.disabled = purchases.children.length >= 100;
  setStatus(purchases.children.length
    ? "Inputs changed. Calculate to refresh the ranking."
    : "Add a purchase to calculate a ranking.");
}

function cell(row, value) {
  const td = document.createElement("td");
  td.textContent = value;
  row.append(td);
  return td;
}

function addPurchase(values) {
  if (purchases.children.length >= 100) return;
  const id = nextId++;
  const row = document.createElement("tr");
  row.dataset.id = String(id);
  row.dataset.added = localDate();
  cell(row, String(id));

  for (const key of keys) {
    if (key === "consequence") cell(row, "—").dataset.result = "urgency";
    const td = cell(row, "");
    const input = document.createElement(key === "alternative" ? "select" : "input");
    input.dataset.key = key;
    input.setAttribute("aria-label", labels[key] + " for purchase " + id);
    input.value = values[key] ?? "";
    if (key === "name") {
      input.type = "text";
      input.maxLength = 120;
      input.required = true;
    } else if (key === "alternative") {
      for (const [value, label] of [["false", "No"], ["true", "Yes"]]) {
        const option = document.createElement("option");
        option.value = value;
        option.textContent = label;
        input.append(option);
      }
      input.value = values[key] ?? "false";
    } else if (key === "needed_in") {
      input.type = "number";
      input.min = "0";
      input.max = "4294967295";
      input.step = "1";
      input.placeholder = "None";
    } else if (key === "price") {
      input.type = "text";
      input.inputMode = "decimal";
      input.pattern = "[0-9]+([.][0-9]{1,2})?";
    } else {
      input.type = "number";
      input.min = "0";
      input.max = "5";
      input.step = "1";
      input.required = true;
    }
    td.append(input);
  }

  cell(row, row.dataset.added);

  for (const key of ["rank", "base", "penalty", "score", "details"]) {
    cell(row, "—").dataset.result = key;
  }
  const action = cell(row, "");
  const remove = document.createElement("button");
  remove.type = "button";
  remove.textContent = "Remove";
  remove.setAttribute("aria-label", "Remove purchase " + id);
  remove.addEventListener("click", () => {
    row.remove();
    changed();
  });
  action.append(remove);
  purchases.append(row);
  changed();
}

function checkName(input) {
  input.setCustomValidity(input.value.trim() ? "" : "Enter a purchase name.");
}

entry.addEventListener("input", () => {
  checkName(entry.elements.name);
});
entry.addEventListener("submit", event => {
  event.preventDefault();
  const values = Object.fromEntries(keys.map(key => [key, entry.elements[key].value.trim()]));
  addPurchase(values);
  entry.reset();
  entry.elements.price.setCustomValidity("");
  entry.elements.name.setCustomValidity("");
  entry.elements.name.focus();
});

settings.addEventListener("submit", event => event.preventDefault());
settings.addEventListener("input", changed);
purchases.addEventListener("input", event => {
  const row = event.target.closest("tr");
  if (!row) return;
  checkName(row.querySelector('[data-key="name"]'));
  changed();
});

calculate.addEventListener("click", async () => {
  if (!customReferenceDate) referenceDate.value = localDate();
  if (!settings.reportValidity()) return;
  for (const row of purchases.children) {
    const inputs = [...row.querySelectorAll("[data-key]")];
    checkName(row.querySelector('[data-key="name"]'));
    for (const input of inputs) if (!input.reportValidity()) return;
  }

  const data = new URLSearchParams();
  for (const key of ["as_of", "necessity_weight", "urgency_weight", "want_weight"]) {
    data.set(key, document.getElementById(key).value);
  }
  const rows = [...purchases.children];
  data.set("count", String(rows.length));
  rows.forEach((row, index) => {
    data.set("p" + index + "_id", row.dataset.id);
    data.set("p" + index + "_added", row.dataset.added);
    for (const input of row.querySelectorAll("[data-key]")) {
      data.set("p" + index + "_" + input.dataset.key, input.value.trim());
    }
  });

  const current = ++revision;
  setStatus("Calculating…");
  try {
    const response = await fetch("/rank", { method: "POST", body: data });
    const body = await response.text();
    if (revision !== current) return;
    if (!response.ok) {
      setStatus(body || "Could not calculate ranking.", true);
      return;
    }
    const result = new URLSearchParams(body);
    const byId = new Map(rows.map(row => [row.dataset.id, row]));
    const count = Number(result.get("count"));
    if (!Number.isInteger(count) || count !== rows.length) throw new Error("Invalid result");
    const updates = [];
    let rank = 0;
    for (let index = 0; index < count; index++) {
      const prefix = "r" + index + "_";
      const row = byId.get(result.get(prefix + "id"));
      if (!row) throw new Error("Invalid result");
      const details = ["necessity_value", "urgency_value", "want_value"]
        .map(key => result.get(prefix + key) ?? "—").join(" / ");
      const timing = result.get(prefix + "age") + " days / " + result.get(prefix + "horizon") + " day horizon";
      const base = result.get(prefix + "base");
      const penalty = result.get(prefix + "penalty");
      const floorNote = base !== null && penalty !== null && Number(penalty) > Number(base)
        ? " · Final floored at zero" : "";
      const skipped = result.get(prefix + "skipped") === "true";
      const review = result.get(prefix + "review") === "true";
      const reason = skipped ? " · Skip: no need, want or delay consequence" : review ? " · Review consequence" : "";
      updates.push({ row, values: {
        urgency: result.get(prefix + "urgency") ?? "—",
        rank: skipped ? "Skip" : String(++rank),
        base: base ?? "—",
        penalty: penalty ?? "—",
        score: skipped ? "—" : (result.get(prefix + "score") ?? "—"),
        details: (timing ? details + " (" + timing + ")" : details) + floorNote + reason
      } });
      byId.delete(row.dataset.id);
    }
    for (const update of updates) {
      for (const [key, value] of Object.entries(update.values)) {
        update.row.querySelector('[data-result="' + key + '"]').textContent = value;
      }
      purchases.append(update.row);
    }
    setStatus("Ranking updated. Details show necessity / urgency / want contributions.");
  } catch (_) {
    if (revision === current) setStatus("Could not read the ranking. Check the local scoring server.", true);
  }
});

changed();
