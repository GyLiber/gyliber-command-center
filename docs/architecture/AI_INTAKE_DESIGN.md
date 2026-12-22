# AI Intake — Design and First Implementation Contract

**Status:** Proposed implementation packet  
**Date:** 2026-12-22  
**Target:** GyLiber Command Center  
**Release policy:** Develop on an isolated branch. Do not change the current application version, publish a release tag, deploy, or alter existing Resolution Control data as part of this packet.

## 1. Purpose

Provide a controlled path for information agreed between Gyile and Luna in a ChatGPT conversation to enter the Command Center without manual retyping.

The first version uses a JSON file as the interchange boundary. It does not require a provider API, direct database access, an AI key, or an MCP connection.

## 2. Responsibility boundaries

- **Luna:** interprets the conversation and prepares a JSON proposal.
- **Gyile:** reviews the proposal and explicitly confirms the import.
- **Command Center:** validates, previews, authorizes, persists, searches, and presents accepted records.
- **PostgreSQL:** authoritative persisted state. The JSON file is a portable interchange/backup artifact, not the live database.

No information is imported merely because it appeared in a conversation. Only explicitly agreed records enter the proposal.

## 3. First-version workflow

1. Gyile and Luna agree on information or an action.
2. Luna prepares a versioned JSON file.
3. Gyile downloads and uploads that file through the authenticated **AI Intake** page.
4. The server validates the complete file without writing records.
5. The page shows a reviewable preview, including record count, titles, categories, and validation/duplicate warnings.
6. Gyile explicitly confirms the import.
7. The server revalidates and persists the accepted records in one database transaction.
8. The board refreshes from PostgreSQL and shows the saved records.
9. The import receipt records the batch identifier, timestamp, counts, and content digest.

A failed validation or database transaction must not partially import a batch.

## 4. Bounded record model

The first version supports only these record kinds:

- `task` — an action or outstanding item;
- `resource` — an available asset, service, account, or useful reference;
- `opportunity` — a potential employment, funding, housing, or other opportunity;
- `note` — agreed operational information that does not fit the other kinds.

Each record has:

| Field | Required | Rule |
|---|---:|---|
| `id` | Yes | Stable UUID generated in the proposal |
| `kind` | Yes | One of the four kinds above |
| `title` | Yes | Short board label; 1–120 characters |
| `summary` | Yes | Plain text; 1–500 characters |
| `details` | No | Plain text; maximum 4,000 characters |
| `status` | Yes | `open`, `in_progress`, `blocked`, or `done` |
| `priority` | Yes | `low`, `normal`, or `high` |
| `target_date` | No | ISO `YYYY-MM-DD`; include only when explicitly established |
| `location` | No | Plain text; maximum 200 characters |
| `links` | No | Array of HTTPS URLs; maximum 10 |
| `source` | Yes | Short provenance label; maximum 200 characters |

The server supplies owner identity, creation/update timestamps, and import metadata. The client cannot assign an owner or authoritative timestamp.

## 5. Interchange envelope

The JSON file has a schema version and one batch identifier. Example values are synthetic:

```json
{
  "schema_version": 1,
  "batch_id": "c55c2e1e-31c9-4d3f-9c5c-1f0c7c7c10d4",
  "created_at": "2026-12-22T09:00:00+02:00",
  "records": [
    {
      "id": "2bd93d6e-7d35-4a7a-84d5-8bb2a8f0e4ad",
      "kind": "task",
      "title": "Review available resources",
      "summary": "Identify current resources and their access requirements.",
      "details": "",
      "status": "open",
      "priority": "high",
      "target_date": null,
      "location": null,
      "links": [],
      "source": "Agreed ChatGPT conversation"
    }
  ]
}
```

The server must reject unknown schema versions, unknown fields where strict parsing is configured, invalid enum values, malformed UUIDs/dates/URLs, oversized strings, empty batches, duplicate IDs, and files exceeding the request limit.

## 6. Duplicate and update policy

The first implementation is **create-only**:

- A repeated `batch_id` with the same digest returns the existing receipt and creates no duplicate records.
- Reusing a `batch_id` with a different digest returns a conflict.
- A record ID already present in the owner's records is reported as a conflict; it is never silently overwritten.
- Matching titles are shown as possible duplicates for human review; title similarity alone does not merge or reject records.
- Editing, merging, and deleting existing records are outside this first packet.

## 7. Persistence and access control

- Use a dedicated AI Intake domain/table; do not reuse or modify Resolution Control tables or event history.
- Scope every record and import receipt to the authenticated GitHub numeric member identity, derived on the server.
- Require the existing member session, same-origin browser context, and a session-bound CSRF token for writes.
- Validate again at commit time and insert the whole batch transactionally.
- Keep import receipts and a digest of the canonical validated payload for traceability. Do not log payload contents.
- Use parameterized SQL and render every user string as text, never HTML.
- Apply `no-store` response policy and existing security headers.
- Enforce finite record, batch, and payload limits in both API and database constraints.

## 8. Data-classification boundary

The initial intake is for GyLiber operational information suitable for the existing member-only environment. The first implementation must not be treated as an approved store for:

- passwords, API keys, tokens, private keys, or recovery codes;
- banking credentials or unrestricted financial records;
- medical/health records or other highly sensitive personal information;
- customer/personnel records;
- Restricted or Critical company information.

The interface must state this boundary before import. If a proposed record appears to contain credentials or highly sensitive content, Gyile must remove it before upload. Classification-aware handling beyond this bounded scope is deferred.

## 9. Minimum member interface

Add a protected `/command/ai-intake` page and an active module-registry entry only when the backend is available.

The page needs only:

1. JSON file picker;
2. **Validate file** action;
3. validation and duplicate report;
4. readable record preview;
5. explicit **Import reviewed records** confirmation;
6. import receipt and current record board;
7. search by title/summary and filter by kind/status;
8. click a row/card to inspect its full record.

All failure states must be explicit. Do not optimistically show unsaved records as persisted. Refresh the board from the server after a confirmed import.

## 10. API outline

- `GET /api/ai-intake` — list the authenticated owner's records.
- `POST /api/ai-intake/validate` — validate and preview a bounded JSON proposal; no writes.
- `POST /api/ai-intake/import` — revalidate, require explicit confirmation and atomically persist one batch.
- `GET /api/ai-intake/imports` — list bounded import receipts.

No route accepts an owner ID from the browser. No arbitrary SQL, code execution, external AI call, automatic background import, or direct database access is exposed.

## 11. Verification requirements

The implementation packet is not complete until tests cover:

- valid and invalid schema input, field limits, malformed dates/URLs, and unsupported versions;
- anonymous and non-owner access rejection;
- missing/invalid CSRF and cross-origin writes;
- duplicate IDs, repeated identical batch, and reused batch ID with changed content;
- all-or-nothing transaction behavior;
- safe rendering of hostile strings;
- empty/error/loading states and confirmation flow;
- board refresh showing only persisted records;
- database-backed tests against PostgreSQL, plus the repository's full CI/Security gates.

A successful HTTP response or a Render deployment marked `live` is not, by itself, proof of end-to-end acceptance.

## 12. Delivery sequence and stop boundary

**Packet 1 — this document:** record the agreed data contract and security boundary. No runtime or existing-data change.

**Packet 2 — simplest working implementation:** dedicated migration, typed Rust service/API, protected upload/preview/confirm page, board, and focused tests. Keep it isolated from Resolution Control. Do not deploy or publish a version tag.

**Packet 3 — owner acceptance:** run exact-head CI/Security, inspect the diff, and have Gyile verify the authenticated workflow on an explicitly selected environment. Decide the appropriate minor-version release only after the repository's existing v0.4.x recovery/acceptance obligations are preserved and the new feature is accepted.

Direct ChatGPT-to-Command-Center integration can be considered later. JSON import remains a usable fallback and keeps the AI provider replaceable.
