let csrf = "";
let selectedEnvelope = null;
let savedRecords = [];

const $ = (id) => document.getElementById(id);
const status = (message) => { $("status").textContent = message; };
const safe = (value) => String(value ?? "");

async function request(path, options = {}) {
  const response = await fetch(path, {
    credentials: "same-origin",
    cache: "no-store",
    ...options,
    headers: {
      Accept: "application/json",
      ...(options.body ? { "Content-Type": "application/json" } : {}),
      ...(csrf && options.method === "POST" ? { "x-ai-intake-csrf": csrf } : {}),
      ...options.headers,
    },
  });
  const data = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(data.error || `Request failed (${response.status})`);
  return data;
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  node.textContent = safe(text);
  if (className) node.className = className;
  return node;
}

function renderBoard() {
  const query = $("search").value.trim().toLocaleLowerCase();
  const kind = $("kind").value;
  const state = $("state").value;
  const records = savedRecords.filter((record) =>
    (!kind || record.kind === kind) &&
    (!state || record.status === state) &&
    (!query || `${record.title} ${record.summary}`.toLocaleLowerCase().includes(query))
  );
  $("count").textContent = `${records.length} shown · ${savedRecords.length} saved`;
  const board = $("board");
  board.replaceChildren();
  if (!records.length) {
    board.append(element("p", "No matching saved records.", "muted"));
    return;
  }
  for (const record of records) {
    const card = document.createElement("button");
    card.type = "button";
    card.className = "ai-card";
    card.append(
      element("span", record.kind.toUpperCase(), "eyebrow"),
      element("strong", record.title),
      element("span", record.summary, "muted"),
      element("small", `${record.status.replace("_", " ")} · ${record.priority}`, "muted"),
    );
    card.addEventListener("click", () => showDetail(record));
    board.append(card);
  }
}

function showDetail(record) {
  const target = $("detail-content");
  target.replaceChildren();
  target.append(element("span", record.kind.toUpperCase(), "eyebrow"), element("h2", record.title));
  for (const [label, value] of [
    ["Summary", record.summary], ["Details", record.details], ["Status", record.status],
    ["Priority", record.priority], ["Target date", record.target_date],
    ["Location", record.location], ["Source", record.source],
  ]) {
    if (value) {
      target.append(element("h3", label), element("p", value));
    }
  }
  for (const link of record.links || []) {
    const anchor = document.createElement("a");
    anchor.href = link;
    anchor.rel = "noopener noreferrer";
    anchor.target = "_blank";
    anchor.textContent = link;
    target.append(anchor, document.createElement("br"));
  }
  $("detail").showModal();
}

async function refreshBoard() {
  const data = await request("/api/ai-intake");
  csrf = data.csrf;
  savedRecords = data.records;
  renderBoard();
}

$("proposal").addEventListener("change", () => {
  $("validate").disabled = !$("proposal").files.length;
  $("preview").hidden = true;
  selectedEnvelope = null;
});
$("validate").addEventListener("click", async () => {
  const file = $("proposal").files[0];
  if (!file) return;
  try {
    if (file.size > 256 * 1024) throw new Error("File exceeds the 256 KiB limit.");
    const envelope = JSON.parse(await file.text());
    const preview = await request("/api/ai-intake/validate", {
      method: "POST", body: JSON.stringify(envelope),
    });
    selectedEnvelope = envelope;
    const panel = $("preview");
    panel.replaceChildren(element("h3", `Review ${preview.record_count} records`));
    panel.append(element("p", `Batch: ${preview.batch_id}`));
    for (const record of preview.records) {
      panel.append(element("p", `${record.kind} · ${record.title} — ${record.summary}`));
    }
    if (preview.already_imported) {
      panel.append(element("p", "This exact batch was already imported. No records were added again."));
      panel.hidden = false;
      status("This batch already has a saved import receipt.");
      return;
    }
    if (preview.duplicate_ids.length) panel.append(element("p", `Conflicting record IDs: ${preview.duplicate_ids.join(", ")}`, "warning"));
    if (preview.possible_title_matches.length) panel.append(element("p", `Possible title matches: ${preview.possible_title_matches.join(", ")}. Review before importing.`, "warning"));
    const confirm = element("button", "Import reviewed records");
    confirm.type = "button";
    confirm.disabled = preview.duplicate_ids.length > 0;
    confirm.addEventListener("click", async () => {
      if (!selectedEnvelope || !window.confirm(`Import ${preview.record_count} records into your Command Center?`)) return;
      confirm.disabled = true;
      try {
        const receipt = await request("/api/ai-intake/import", {
          method: "POST", body: JSON.stringify(selectedEnvelope),
        });
        status(`Import saved: ${receipt.record_count} records · batch ${receipt.batch_id}`);
        selectedEnvelope = null;
        panel.hidden = true;
        await refreshBoard();
      } catch (error) {
        status(`Import failed: ${error.message}`);
        confirm.disabled = false;
      }
    });
    panel.append(confirm);
    panel.hidden = false;
    status("Validation complete. Review every record before importing.");
  } catch (error) {
    status(`Validation failed: ${error.message}`);
  }
});

for (const id of ["search", "kind", "state"]) $(id).addEventListener("input", renderBoard);
refreshBoard().then(() => status("Board loaded. Select a JSON file to begin."))
  .catch((error) => status(`Unable to load private board: ${error.message}`));
