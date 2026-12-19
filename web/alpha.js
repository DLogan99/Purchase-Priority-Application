"use strict";

const settings = document.getElementById("settings");
const entry = document.getElementById("entry");
const purchases = document.getElementById("purchases");
const status = document.getElementById("status");
const calculate = document.getElementById("calculate");
const add = document.getElementById("add");
const keys = ["name", "necessity", "urgency", "want", "price", "date"];
const labels = {
  name: "Name", necessity: "Necessity", urgency: "Urgency",
  want: "Want", price: "Price", date: "Purchase date"
};
let nextId = 1;
let revision = 0;

const today = new Date();
document.getElementById("as_of").value = [
  today.getFullYear(), String(today.getMonth() + 1).padStart(2, "0"),
  String(today.getDate()).padStart(2, "0")
].join("-");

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
  cell(row, String(id));

  for (const key of keys) {
    const td = cell(row, "");
    const input = document.createElement("input");
    input.dataset.key = key;
    input.setAttribute("aria-label", labels[key] + " for purchase " + id);
    input.value = values[key] ?? "";
    if (key === "name") {
      input.type = "text";
      input.maxLength = 120;
      input.required = true;
    } else if (key === "price") {
      input.type = "text";
      input.inputMode = "decimal";
      input.pattern = "[0-9]+([.][0-9]{1,2})?";
    } else if (key === "date") {
      input.type = "date";
    } else {
      input.type = "number";
      input.min = "0";
      input.max = "5";
      input.step = "1";
      input.required = true;
    }
    td.append(input);
  }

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

function checkPair(price, date) {
  price.setCustomValidity("");
  date.setCustomValidity("");
  if (price.value.trim() && !date.value) {
    date.setCustomValidity("Enter a purchase date with the price.");
  } else if (date.value && !price.value.trim()) {
    price.setCustomValidity("Enter a price with the purchase date.");
  }
}

function checkName(input) {
  input.setCustomValidity(input.value.trim() ? "" : "Enter a purchase name.");
}

entry.addEventListener("input", () => {
  checkPair(entry.elements.price, entry.elements.date);
  checkName(entry.elements.name);
});
entry.addEventListener("submit", event => {
  event.preventDefault();
  const values = Object.fromEntries(keys.map(key => [key, entry.elements[key].value.trim()]));
  addPurchase(values);
  entry.reset();
  entry.elements.price.setCustomValidity("");
  entry.elements.date.setCustomValidity("");
  entry.elements.name.setCustomValidity("");
  entry.elements.name.focus();
});

settings.addEventListener("submit", event => event.preventDefault());
settings.addEventListener("input", changed);
purchases.addEventListener("input", event => {
  const row = event.target.closest("tr");
  if (!row) return;
  checkPair(row.querySelector('[data-key="price"]'), row.querySelector('[data-key="date"]'));
  checkName(row.querySelector('[data-key="name"]'));
  changed();
});

calculate.addEventListener("click", async () => {
  if (!settings.reportValidity()) return;
  for (const row of purchases.children) {
    const inputs = [...row.querySelectorAll("[data-key]")];
    checkPair(row.querySelector('[data-key="price"]'), row.querySelector('[data-key="date"]'));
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
    for (let index = 0; index < count; index++) {
      const prefix = "r" + index + "_";
      const row = byId.get(result.get(prefix + "id"));
      if (!row) throw new Error("Invalid result");
      const details = ["necessity_value", "urgency_value", "want_value"]
        .map(key => result.get(prefix + key) ?? "—").join(" / ");
      const timing = ["days", "lead"]
        .filter(key => result.has(prefix + key))
        .map(key => key + " " + result.get(prefix + key)).join(", ");
      const base = result.get(prefix + "base");
      const penalty = result.get(prefix + "penalty");
      const floorNote = base !== null && penalty !== null && Number(penalty) > Number(base)
        ? " · Final floored at zero" : "";
      updates.push({ row, values: {
        rank: String(index + 1),
        base: base ?? "—",
        penalty: penalty ?? "—",
        score: result.get(prefix + "score") ?? "—",
        details: (timing ? details + " (" + timing + ")" : details) + floorNote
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

addPurchase({ name: "A", necessity: 5, urgency: 5, want: 3 });
addPurchase({ name: "B", necessity: 5, urgency: 4, want: 1 });
