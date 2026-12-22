# Current next action — resource inventory organisation (2026-12-22)

The 22 resource records imported through AI Intake are the starting inventory. The next step is a **review-only organisation pass**:

1. Review the existing records.
2. Group them into a small number of practical categories.
3. Mark each record's status only where the existing information supports it (for example: available, in progress, pending, or access-limited).
4. Leave uncertain details unchanged and identify them for later clarification.

Do not change the database, add features, or redesign the Command Center during this pass. Decide whether any application changes are actually needed only after reviewing the records.

Creating accounts on opportunity platforms is a separate activity. Profile completion and standardising profile information are deferred to a later pass.

**Stop point:** record this plan and resume with the inventory review when Gyile is ready.

---

# GyLiber Command Center — Next Development Plan

## Current incident — 2026-11-12: restore service on Neon

The live Render service is failing during startup because the previous free PostgreSQL instance `dpg-dauc350u01pc73elguf0-a` is suspended after expiry (`2026-10-30T08:00:20Z`). Render application logs on 2026-11-12 show DNS resolution failure for the old database host and `unable to connect to PostgreSQL session store`. The web-service deploy record being `live` does not mean the app process is healthy.

**Immediate plan:**
1. The dedicated Neon Free PostgreSQL 18 project is provisioned in Frankfurt. Keep `gyliber-mobile-systems-lab` untouched.
2. Finish exact-head CI and Security checks for PR #65, verify the generated Cargo.lock, and merge the SQLx TLS/Neon compatibility patch.
3. Replace only Render's `DATABASE_URL` secret with the direct endpoint URL `ep-polished-firefly-b9j1mq8g.c-7.eu-central-1.aws.neon.tech`. The previous value used a disabled `-pooler` host and caused DNS failures. Preserve all other secrets; never commit credentials.
4. Confirm Render deploys the merged source (auto-deploy is disabled); if the environment change does not trigger deployment, explicitly trigger it. Verify startup migrations and health.
5. Test live login initiation and persistent session creation, then confirm protected Resolution Control routes. The maintainer must complete GitHub sign-in and restore the saved workflow backup **plus** the newest separate deletion ledger through the protected UI. Verify the 16 commitments and internal-target label. No direct SQL restore or test reset.
6. Only after owner acceptance, publish **v0.4.1** as a maintenance patch.

See [Neon database migration and recovery runbook](NEON_DATABASE_MIGRATION.md). The project and database are provisioned; Render's direct-host secret update, corrected deployment, owner sign-in, and private restore remain outstanding. Keep the current release line at v0.4.x; do not start Mathematical Experiment Bench or another feature. No paid resources are authorized.


**Document status:** Active roadmap  
**Planning date:** 2026-09-30  
**Last development update:** 2026-11-12
**Current release:** v0.4.0 Resolution Control — published baseline; hosted application currently unavailable because its expired Render free PostgreSQL instance is suspended
**Next development line:** v0.4.x maintenance patches only: restore the existing live application on a dedicated Neon PostgreSQL database, recover the existing private workspace, and improve reliability without expanding scope.
**Product principle:** maximize useful state and action per unit of human attention.

**Current packet:** Recover the existing v0.4.0 application using Neon. No new features. Do not reset, purge, or overwrite the 16-commitment workspace.

## Publication and next actions — 2026-10-13

The [v0.4.0 release](https://github.com/GyLiber/gyliber-command-center/releases/tag/v0.4.0) is published and its lightweight tag resolves to `36854dca1a4ab72d5175267abf7489bf684cecc9`, the same source Render marked live in `dep-db6pnrjl550s739jsbr0`. CI and Security passed for PR #56's exact head. Owner UI acceptance and retention of both private recovery files are maintainer reports, not independent recovery of the actual exports.

**Next independently bounded packets, in order:** (1) Before the **2026-10-30T08:00:20Z** database expiry, recheck retained current backup **and newest separate deletion ledger** securely; review each visible official date/time against owner notices and ensure the internal target remains clearly non-official. No high-sensitivity records. (2) Establish reproducible empty disposable database restore with synthetic records, latest deletion metadata, rejection of deleted source and controlled error responses; preserve run IDs and restoration evidence. Existing CI synthetic PostgreSQL tests cover mechanisms, but are not proof of the owner's export bytes or successor-host continuity. (3) Separately decide whether/how to instantiate an empty replacement pilot after expiry; do not create paid storage or assume continuous uptime. (4) When explicitly authorized, scope one demonstrable Mathematical Experiment Bench slice from its v1.0.0 design, with a precise mathematical contract, reproducible inputs/results and tests; only then consider a next minor version. (5) Continue to document verified source, deployed source, owner acceptance and tag separately at each subsequent release. No implicit automatic publication.

**Stop point:** no additional feature or infrastructure action in this documentation-only closure.

## Owner read-only UI acceptance — 2026-10-13

After merge of [PR #54](https://github.com/GyLiber/gyliber-command-center/pull/54) as `204c678c74eff80f0d0899150f473ae9c9434c45` and [Render deployment `dep-db6p4n8m7kps73aprnpg`](https://dashboard.render.com/web/srv-dau0307lot8c7395m6vg) reporting `live` at 2026-10-13T02:10:09Z, the maintainer reported **"checks passed"** in response to the prescribed signed-in read-only check (refresh, 16 commitments, search/filter, Show all, readability). This is **maintainer-reported acceptance**, not independent inspection of the private member session or separate source-notice date audit. No new import, reset, purge, or restoration was part of this check.

**Custody update — 2026-10-13:** Following the earlier read-only UI check, Gyile explicitly reported **"both files successfully downloaded and saved"** (workflow backup and separate deletion ledger). This confirms *maintainer-reported independent file retention*; the assistant has not inspected the bytes, validated the export pair's generation/checksums, verified encryption or tested restoration. Never put either file in public GitHub or logs.

**Storage disposition — owner choice A, 2026-10-13:** Gyile selected **disposable pilot**, not paid/persistent hosting. Continue using the current live free PostgreSQL only until its expiry on **2026-10-30T08:00:20Z**; do not auto-upgrade, provision a paid database, or promise uninterrupted storage. Treat the downloaded workflow backup and separately retained latest deletion ledger as the owner's private export artifacts. The original 16 records must not be purged, overwritten, re-imported or reset for testing. Before expiry, explicitly warn the owner to retain and safeguard both files, and record that service continuity and data accessibility may be interrupted or lost. Future restoration requires an empty migrated replacement workspace, newest valid deletion metadata, authenticated owner review and a demonstrated restore; an export alone is not proof of recoverability. Changing to persistent storage requires a separate owner decision.

**Still gated:** synthetic clean disposable database recovery and deletion-barrier demonstration, and owner review of exact recorded dates/SAST and the internal-target classification. The application remains formally at v0.3.0; v0.4.0 must not be tagged until its remaining release criteria are evidenced. Do not tag/publish v0.4.0 or assert durable storage until these gates have evidence. Accepted application version remains v0.3.0.

## Current polish and return plan — 2026-10-12

The complete core/readiness/report/recovery interfaces exist. The 16-commitment maintainer report is preserved by merged PR #53; start from `48360465acaee95c0555809f7a17a590a84cbd90`. Polish only All deadlines: local search/module/time-group filters, shown/total counts, clear reset/empty state, preserved ledger and observed-session clearing. Correct outdated synthetic-only wording. This is read-only presentation polish, not a new data model or release.

After exact-head CI/Security and synthetic desktop/mobile review, merge/deploy the existing service, verify source/health/assets/authentication boundary, document evidence and **stop**. Once live, ask Gyile to open Resolution Control, Refresh state, check all 16 with filters clear, search a known module/date, narrow a time group, View obligation, then Show all obligations. No import, capture, purge or restore is needed for this check. Synthetic tests cannot certify personal comfort or owner dates.

Remaining work on return, as separate bounded packets:

1. Record owner filter/date/SAST/target-label acceptance and independently retained **both** backup and latest deletion ledger. Keep those files out of public PRs. Correct only evidenced discrepancies; infer no missing actions, dates or readiness.
2. Demonstrate independent clean-database recovery with newest deletion metadata and deleted-source rejection; decide storage disposition before **2026-10-30T08:00:20Z** (10:00:20 SAST). Use disposable synthetic records for engineering tests; never reset the populated live workspace as a test.
3. Only after scoped hosted/recovery/storage acceptance, prepare the formal v0.4.0 version/release/tag and verify publication. v0.3.0 remains the accepted/tagged release until then.

Do not extend other modules or start Mathematical Experiment Bench in this packet. View filters require no paid infrastructure or signup.

## Current stopping checkpoint — 2026-10-10: 16 live commitments visible (maintainer-reported)

**Owner acceptance report:** Gyile confirmed **"16 commitments visible"** after following the authenticated deadline-only import instructions. This establishes maintainer-observed visibility of the intended commitment count in the live member UI; Sol did **not** observe the private owner session, inspect the underlying event stream or independently verify all dates, the 1-resolution/17-event counts, export files or the restoration acknowledgement. Do not represent these additional checks as complete.

**Deployed and verified source:** All-Deadlines PR #51 merged as `f11cfd619e7844821d003794dde8f7702f7ba4f9`, then target-only-label correction PR #52 merged as `670848721f86fe6c33eab217385b58573be8a6ec` after its exact-head CI and Security passed ([CI](https://github.com/GyLiber/gyliber-command-center/actions/runs/38073409312), [Security](https://github.com/GyLiber/gyliber-command-center/actions/runs/38073409362)). Render deployment `dep-db57nuajnfac739hb3q0` reported **live** at `2026-10-10T17:57:58.293325Z`, with existing Resolution Control PostgreSQL tables checked during startup. The module remains behind existing GitHub-member authentication. The expected scope is **15 user-supplied hard deadlines and 1 separately labelled 23 October internal/preferred finish target**; never claim the latter is an official university deadline. Private source Markdown and import JSON were never committed to GitHub.

**Next owner tasks, before formal v0.4.0 acceptance:** (1) Verify the real visible dates, exact SAST clock times and the target-only badge against the owner's source notices; report any discrepancy. (2) If not already securely retained, use **Download backup and deletion ledger** to save **both** unencrypted JSON files independently of Render and public GitHub; never publish them. (3) Verify one fresh signed-in refresh, navigation and readability. (4) Before the **2026-10-30T08:00:20Z** free PostgreSQL expiry, choose deliberate discard/export or durable replacement, and demonstrate recovery if records must survive. Record the actual backup custody and recovery proof separately. Keep higher-sensitivity records out of this disposable pilot.

**Release boundary and stop:** The feature is live and the 16-count has been confirmed by the maintainer, but comprehensive authenticated/recovery acceptance has not yet been independently established. **v0.3.0 remains the last formally accepted/tagged application release; no v0.4.0 tag or production deployment is part of this documentation-only batch.** On resumption, begin with backup custody/date review and the storage-expiry decision; do not repeat an import or purge an existing workspace. **Stop for today.**

## Previous checkpoint — 2026-10-10: actual dates onboarding, pending member restore

The prior [All-Deadlines feature PR #51](https://github.com/GyLiber/gyliber-command-center/pull/51) merged at `f11cfd619e7844821d003794dde8f7702f7ba4f9`; Render [deploy `dep-db57grjbc2fs73ejlij0`](https://dashboard.render.com/web/srv-dau0307lot8c7395m6vg) reports **live** at `2026-10-10T17:42:57.604914Z`. Gyile personally confirmed the member **All deadlines** section appears but contains **no deadline records**. A page existing is not evidence that actual records are populated. No release tag change.

**Confirmed owner-approved minimal schedule:** A privately held local v1 JSON backup contains 1 resolution, 15 actual dated course commitments and 1 **internal 23 October preferred finish target** (16 commitments, 17 sequential create events, zero actions or threats). The SHA-256 digest matches the locally assembled Rust JSON tuple format; **server-side restore has not yet been demonstrated**. All dates originate in the user's supplied source document, not independently verified university notices. Its private document and the JSON file must not enter public GitHub. The unresolved CS344 sick test date remains omitted, not guessed.

**Display correction:** The initial overview categorized the internal target under `Date unknown`, because it stored that date in `schedule.earliest_finish` with a null hard deadline. The bounded fix branch `fix/resolution-target-only-overview-2026-10-10` uses a target-only date when no hard deadline exists, labels it **Internal/preferred finish target · no hard deadline**, counts it separately, and keeps chronological ordering. The record must never be presented as an official institution deadline. Existing owner isolation, data model, migrations, CSRF and authenticated restore remain unchanged.

**Next manual owner action (required for useful populated live pilot):** With the fix deployed only after exact-head CI/Security, open `https://gyliber-command-center-1bym.onrender.com/command/resolution-control` in the existing signed-in member session. First check that **workspace is truly empty: 0/16 outcomes, 0/64 obligations, revision 0**; *no data in All deadlines alone is not proof of empty storage*. If any preexisting records/history exist, stop; do not purge. In the private recovery section click **Download latest ledger only** and retain that authentic metadata file, then **Restore into an empty workspace**: select the conversation-held `resolution-control-DEADLINES-ONLY-pilot-v1.json` and the freshly downloaded separate ledger, check acknowledgment, click **Restore reviewed backup**, confirm. Never use a fabricated empty ledger or direct SQL insertion. If save becomes uncertain, retry **the identical request**, not a new one. On server success expect revision 17, 1 outcome, 16 obligations (15 deadline, 1 target-only), no invented actions/threats; check key official dates and 23 October internal target display. Download a fresh private backup **and** newest separate deletion ledger to independent storage. Report any error code verbatim, without secrets.

**Next engineering gate:** Observe Gyile's actual import, signed-in dashboard, keyboard/mobile comfort, correct SAST calendar/time and refreshed sessions; investigate any guard/replay/checksum error rather than bypass it. Formal v0.4.0 tagging/release awaits accepted end-to-end functionality plus intentional disposition of the expiring free PostgreSQL 18 database (expires `2026-10-30T08:00:20Z`). Until that deadline, keep this strictly disposable and independently backed up. Do not import high-value privacy records. After the documentation and deployment checkpoint, **stop for today**.

## Current hosted pilot / stopping checkpoint — 2026-10-09

At the maintainer's direction, launch the **deadline-only, disposable member pilot**, not the full personal/private historical case file. The deployed Rust app now includes Resolution Control and is **live on Render** at source `df0721db8dc29ddae7285deb88e0383bb4db5523` (activation deploy `dep-db47a1dg1s2s738gd2d0`, live `2026-10-09T05:01:39Z`), with `RESOLUTION_CONTROL_ENABLED=true`. Existing protected endpoint: `https://gyliber-command-center-1bym.onrender.com/command/resolution-control`. Startup/migration and service-live logs verified; the signed-in owner page and private restore have **not** been personally accepted or verified yet.

The prospective local, non-GitHub import contains **1 generic resolution, 15 actual dated deadlines and 1 separately labelled internal readiness target**, **0 fabricated actions, 0 detailed threats, no verification claims**. The source private document and local JSON **are not repository assets**. This is an intentionally time-limited service trial. There has been **no confirmed authenticated owner import**, no real browser-based recovery test, no v0.4.0 release/tag, and no database durability guarantee.

**Next actions in strict order (begin with the first; pause on mismatch):**

1. **Gyile's first manual action:** Open the member route and sign in; confirm authenticated access, readable/calm dark UI, exact observed revision/generation and whether the workspace is empty. If any earlier records exist, stop and preserve them. Do not purge or overwrite to make room for this import.
2. **Protected import only after empty-state confirmation:** Independently download/check latest deletion metadata. Select the locally held deadline-only JSON, then the *newest* separately retained recovery-metadata JSON, confirm and restore through the member UI. No direct database insertion, public GitHub upload, browser-script impersonation, fabricated data, or weakened deletion marker handling. A rejected restore is a **failure to investigate**, not grounds to override guards.
3. **Verify resulting state:** server acknowledgement and refreshed owner-bound view, exactly **16 commitments** (15 scheduled + internal target), 1 generic resolution, no made-up actions, no threats, the correct explicit SA UTC+02:00 clock times, appropriate date-only precision, correct display of the internal target as non-official, and no implicitly verified readiness. Review on mobile/keyboard as possible.
4. **Recovery custody:** Download the new private workspace export **and** the latest independent deletion ledger, retain both outside Render and source control, test the reported daily snapshot and later reauthentication. The hosted restore/recovery safety case is still incomplete until these steps are evidenced.
5. **Before promoting or expanding privacy scope:** Resolve the Render free PostgreSQL 18 expiration **2026-10-30T08:00:20Z** with a durable-storage decision or deliberate discard/export before expiry. The empty external SQL IP allowlist blocked direct admin querying; do not weaken it merely to inspect. Gyile's actual utility/eye-comfort acceptance and appropriate backup/recovery evidence are still required before a formal application **v0.4.0 tag/release**.

**Stop for today:** Do not add code, schedule a deploy, import user data, activate another module, publish a tag or modify the database in this checkpoint. v0.3.0 is the last accepted and tagged app release, despite the newer code already hosted.

## 1. Current position

The Command Center has a verified live vertical slice:

- public GyLiber landing surface
- About / Work / Links
- member-access entry
- GitHub OAuth + PKCE boundary
- explicit member allowlist
- protected Command Center
- typed module registry
- protected live-state surface
- repository/resource observability
- public health endpoint
- security headers and request tracing
- CI + security scanning
- Docker-based deployment
- runtime release/build provenance
- safe public-only bootstrap
- live managed-host deployment
- deployment and demonstration runbooks
- documented provider-independent public-domain strategy

The live v0.3.0 application release includes the durable-session/container correction and reviewed mathematical playground. Gyile confirmed final deployment, all four playground checks, health status/version, Live State version and deployment commit; see [the release evidence](RELEASE_0_3_0.md). The current environment remains an engineering/demo environment. It is **not** an authorization to load critical company information.

## 2. Deferred external dependency

### Canonical public address

The canonical GyLiber-owned public domain remains the long-term target:

- preferred: `https://gyliber.com/`
- fallback: `https://hq.gyliber.com/`

**Domain purchase is deferred for now because of budget.** Development does not block on the purchase. The current managed-host URL remains the temporary public address until a GyLiber-owned domain is secured.

When the domain is eventually secured, perform the documented DNS, TLS and GitHub OAuth callback migration, then remove the provider-generated hostname from client-facing material.

## 3. v0.3 — Operational hardening

The next development line should strengthen the platform before expanding the amount of information it handles.

### 3.1 Durable application/session boundary

**Implementation status: merged through PR #22; subsequent hosted deployment observed. Full signed-in session continuity across a hosted restart remains an acceptance check.**

The application now uses a PostgreSQL-backed session store in production and retains an in-memory store only for local/development operation. Production refuses to start without `DATABASE_URL`.

Automated CI exercises the PostgreSQL store against an ephemeral PostgreSQL 18 service and verifies session create/save/load/delete behavior.

The first controlled Render deployment of the merged implementation failed at Docker build time because the `migrations/` directory was omitted from the image build context. Merged PR #22 adds the missing `COPY migrations ./migrations` step.

Acceptance evidence:

- sessions survive a service restart;
- session expiry/revocation is explicit;
- secrets remain outside source control;
- failure of the persistence layer fails safely;
- tests cover session lifecycle and failure behavior;
- CI passes formatting, compiler checks, Clippy, tests and advisory audit with PostgreSQL available;
- a successful hosted deployment starts with the migration available inside the container.

### 3.2 Database foundation

**Implementation status: schema/migrations and PR #22 container correction merged; subsequent hosted activation observed. Managed-database durability, backup and restore remain unverified.**

PostgreSQL is introduced as a controlled platform capability, not as a reason to load sensitive company data immediately.

A temporary free Render PostgreSQL 18 instance is currently available for development verification and expires on **2026-10-30**. It is not permanent storage or backup infrastructure.

Scope:

- versioned migrations;
- connection configuration;
- least-privilege database account;
- startup/readiness behavior;
- migration verification;
- database health diagnostics.

Acceptance evidence:

- deterministic migration from an empty database;
- application startup with persistence available;
- safe behavior when persistence is unavailable;
- CI coverage for migration assumptions.

### 3.3 Audit/event persistence

Move beyond process-local audit signals toward a durable, queryable event boundary.

Initial event classes:

- authentication lifecycle;
- protected-access denial;
- external-source failure;
- administrative/configuration changes.

The first persisted audit store should contain operational metadata, not sensitive business payloads.

Acceptance evidence:

- events have stable codes;
- timestamps are authoritative;
- actor identity is represented appropriately;
- sensitive values are not logged;
- retention expectations are documented.

### 3.4 Contract and engagement record boundary

Introduce a security-gated internal capability for recording active and planned GyLiber client engagements. The first design should cover contract/engagement identity, lifecycle status, key dates, scope summary, commercial milestones and links to controlled agreement documents without storing real records in the current release.

Default classification is **CONFIDENTIAL**. Any field containing more sensitive client, financial, credential or personnel information must be classified separately and may require **RESTRICTED** or **CRITICAL** handling.

Acceptance evidence:

- records are available only through authenticated, authorized member operations;
- authorization is enforced server-side at the resource/action boundary;
- sensitive payloads are excluded from public pages and unauthenticated APIs;
- create/update/delete operations produce durable audit events;
- agreement files are stored in controlled object storage rather than ordinary source-controlled assets;
- retention, deletion and backup/recovery expectations are documented before real contracts are onboarded.

### 3.5 Deployment verification

Make deployment health a first-class release gate.

Target loop:

`commit → CI → security → merge → deploy → health verification → release evidence → tag publication/verification`

Acceptance evidence:

- deployment result is captured;
- `/api/health` is checked automatically or through an explicit runbook;
- the running release identifies its source revision;
- failures are visible without inspecting source code manually.

## 4. v0.3 — Integration boundary

After the reliability foundation, expand the Command Center's usefulness through bounded integrations.

### 4.1 Typed integration adapters

Create a common backend contract for read-only external sources.

Each adapter should expose:

- source identity;
- fetched timestamp;
- freshness state;
- normalized status;
- bounded timeout;
- bounded result size;
- explicit unavailable/error state;
- authorization context.

No integration should silently become a generic proxy to the internet.

### 4.2 Repository and resource observability

Evolve the current repository/resource monitors into reusable typed capabilities.

The goal is not simply “more dashboards.” The goal is a common operational model that lets new sources plug into the Command Center without rewriting the entire UI.

### 4.3 Module lifecycle

Formalize module metadata:

- identity;
- display priority;
- route;
- classification;
- availability;
- freshness requirements;
- required permissions.

The registry remains the control-plane contract.

## 5. v0.4 — Command-center experience

Only after the backend contracts are stable should the UI become materially richer.

Potential capabilities:

- operational overview;
- event timeline;
- source freshness board;
- actionable alerts;
- resource drill-down;
- configurable module ordering;
- compact “what changed” views.

The interface should remain calm and high-signal rather than turning into a collection of decorative widgets.

## 6. v0.5+ — Identity and security maturation

Before any high-impact private information is onboarded:

- evaluate an identity architecture beyond the current GitHub-only boundary;
- introduce stronger authentication such as OIDC and/or WebAuthn/passkeys where justified;
- establish role-based authorization;
- centralize policy evaluation;
- define sensitive-operation approval/audit controls;
- implement stronger secret management;
- add SBOM and container security verification;
- perform independent security review.

No critical data should enter the system before these controls have evidence behind them.

## 7. v1.0 — Mature platform contract

v1.0 should represent a stable platform contract rather than simply “more features.”

Expected platform capabilities:

- stable canonical public identity;
- mature member identity and authorization;
- durable operational state;
- typed resource and integration registry;
- audit/event timeline;
- reliable observability;
- durable object storage;
- independent backup and recovery;
- documented RPO/RTO by data class;
- restore testing;
- modular knowledge/resource/operations surfaces;
- extraction of independently deployed services only where an actual boundary is justified.

## 8. Architectural guardrails

The following remain in force throughout development:

1. **Backend is the trust authority.**
2. **Protected access is deny-by-default.**
3. **The browser never becomes the authorization source.**
4. **Critical data remains gated until infrastructure, identity, audit and recovery evidence exist.**
5. **The hosting provider is replaceable infrastructure, not product identity.**
6. **No microservice is introduced merely for architectural appearance.**
7. **Every material feature needs a documented boundary and automated acceptance evidence.**
8. **When evidence invalidates an earlier design assumption, correct it and preserve the reasoning in history.**

## 9. Development order

```text
DURABLE SESSIONS
      ↓
POSTGRES FOUNDATION
      ↓
AUDIT/EVENT PERSISTENCE
      ↓
CONTRACT / ENGAGEMENT RECORD BOUNDARY
      ↓
DEPLOYMENT VERIFICATION
      ↓
TYPED INTEGRATION BOUNDARY
      ↓
RESOURCE / MODULE OBSERVABILITY
      ↓
RICHER COMMAND-CENTER UX
      ↓
STRONGER IDENTITY + AUTHORIZATION
      ↓
BACKUP / RECOVERY EVIDENCE
      ↓
v1.0 PLATFORM CONTRACT
```

The order is intentional: **reliability and control precede sensitive information and feature scale.** The canonical-domain cutover is deliberately deferred and is not a blocker for the v0.3 engineering line.

## 10. Definition of progress

A milestone is considered complete when it produces all of the following:

- implementation artifact;
- documentation update;
- automated verification;
- source commit;
- deployment evidence when applicable;
- visible product behavior when applicable;
- explicit known limitations.

A feature that exists only in source code but cannot be demonstrated or verified is not treated as finished.

### Current development checkpoint

Sol resumed development from Luna's PR #22 checkpoint on 2026-10-01 at Gyile's request. See `docs/governance/DEVELOPMENT_HANDOFF.md` for scope, attribution and remaining work.

PR #22 now also makes the production dependency graph reproducible and adds an automated production-container build/startup gate. The test uses a disposable PostgreSQL 18 database, verifies migration from an empty database, production refusal without `DATABASE_URL`, health/static assets, anonymous access controls and restart with persisted OAuth session metadata.

PR #22 and design PR #23 were merged after CI/Security. PR #24 added the member playground and was merged; its frontend was observed live after Gyile redeployed Render on 2026-10-02. Public health and anonymous access checks passed. Gyile's first real Gemini draft failed, so successful provider authoring and runtime Git publishing are still open gates; see [current evidence and recovery](MATH_PLAYGROUND.md).

The 2026-10-02 provider/documentation stopping scope ended when Gyile explicitly resumed development on 2026-10-03. PR #25 merged the safe provider diagnostics; PR #26 merged the Gemini 3 compatibility correction, each after exact-head CI/Security. The recommended private model setting is `gemini-3.5-flash-lite`; its configuration and real account access are not independently certified.

On resumption Gyile answered **“Not tested yet”** for the live draft retest. Sol therefore keeps AI generation and runtime Git publication pending and proceeds independently with the requested [calmer dark visual release](../architecture/MATH_PLAYGROUND_DESIGN.md#next-minor-release-calmer-dark-visuals), testable using synthetic demonstrations without a provider account.

PR #27 merged after exact-head CI/Security and screenshot review. It adds exhibit bundle 0.2.0, a dark renderer and panels, all three subdued palettes, explicit animation opt-in, and exact-byte preservation of older packages. The mathematical engine algorithms and formal reveal are unchanged; proofs remain deferred to capability 0.3.0. Browser CI records desktop/mobile screenshots for review. Automated contrast checks do not establish Gyile's individual eye comfort.

On 2026-10-03 Gyile reported manually deploying the latest commit and that the site is Live. Sol independently observed HTTP 200 health and live frontend/CSS bytes matching PR #27; the authenticated running-revision field was not inspected. Real AI generation and runtime Git publication still require the independent acceptance checks below. Sol prepared an original 1,477-byte metric-space `.tex` smoke test, successfully compiled locally; it is synthetic material, not coursework. The current renderer should use a mnemonic and the reveal must preserve the complete general definition.

### New direction after the metric-space request failed

Gyile's one synthetic metric-space attempt returned the safe `ai_provider_unavailable` message on 2026-10-03. The error does not identify its network/upstream cause. At Gyile's direction, further provider recovery is not a prerequisite for the next work unit. The three fixed outcomes remain LaTeX input, interactive mathematics and reproducible repository code.

Original delivery sequence (historical; implementation and the current pause/resumption checkpoint follow below):

1. Use the [external authoring template](prompts/MATH_PLAYGROUND_EXTERNAL_AUTHORING.md) and [ADR-0011](../architecture/ADR-0011-manual-math-authoring.md). Initially Gyile returns the generated proposal to Sol for review/integration; the site has no arbitrary-package Import action yet.
2. Deliver one reviewed interactive metric example from the synthetic LaTeX: the finite real-line subset `{1,3,4}`, direct/detour distances from `|x-y|`, and the full general metric definition in the reveal. Keep the existing dark/paused controls and classify the finite illustration accurately.
3. Preserve the complete accepted code/tests/manifest in Git, register it in an approved catalog, pass CI/Security, deploy and verify exact live bytes. A directory on an artifact branch alone is not a deployed gallery entry.
4. Verify no-AI replay from a fresh checkout without the private derivative database, mathematical/source fidelity, archived-version retention, keyboard/mobile behavior and Gyile's practical comfort/usefulness.
5. Generalize curated catalog/archive access. Add bounded data-only recipe import for registered models only after the pilot works. General executable uploads require separate isolation/review design; never run pasted programs in the signed-in member page.

The PR #28 prompt-control plan remains useful for source selection, missing context and output limits, but external authoring and publication now have priority. Existing hosted authoring/publishing acceptance is still incomplete; no new paid service or account is required for the pilot, and this planning change does not remove the deployed integration.

The canonical domain remains deferred. The wider company roadmap resumes section 3.3 (durable audit/event persistence) before activating any contract/engagement records; playground work does not satisfy those prerequisites.

### Implemented external-authoring checkpoint

On 2026-10-03 Sol completed the initial reviewed publication workflow in source: browser-local LaTeX prompt preparation; metric-couriers with deterministic distances and full general definition; immutable hashed replay package; build-time approved member catalog; archive-only/direct version access; full package download; standalone no-AI/no-database viewer and CI coverage. See [usage, acceptance and replay](MATH_PLAYGROUND_MANUAL_AUTHORING.md). The pilot uses original synthetic content. Other packages need explicit developer review and public rights approval. Existing hosted authoring remains optional.

### Temporary pause and ordered resumption — 2026-10-03

Gyile requested a repository review and documentation update before stopping temporarily. Sol audited `main` at `70a2177e952138f174a90dc6aee7c9253f6e22b4`: PR #30 implementation and PR #31 evidence are merged, no pull requests were open, and post-merge CI `37107340539` and Security `37107340552` succeeded. See the [current handoff](../governance/DEVELOPMENT_HANDOFF.md#current-temporary-pause-checkpoint--2026-10-03) for linked evidence. **Development may pause now. Hosted acceptance remains pending and may wait until resumption.**

1. Confirm the Render deployed revision includes PR #30; deploy latest main only if necessary. Complete and record the four [member-site acceptance checks](MATH_PLAYGROUND_MANUAL_AUTHORING.md#verified-repository-checkpoint-and-hosted-handoff). Fix a concrete failure before expanding the feature.
2. Ask Gyile to judge the pilot's eye comfort and recall benefit. Record the result; automated tests cannot establish personal usefulness.
3. Review one actual course-source proposal, including source rights, complete-concept selection and mathematical fidelity, before converting many concepts or extending storage/automation. Consider bounded data-only recipes after that evidence.

The existing catalog, archived replay, prompt preparation, formal definition and fresh-checkout tests are completed work; do not repeat their initial implementation. Arbitrary executable import, proof checking, provider retesting and the wider audit roadmap remain deferred. The temporary database expiry on 2026-10-30 still applies; this pause does not establish durable hosting or backup readiness.

### Resumed release completion — 2026-10-03

Gyile explicitly resumed development and asked whether the completed playground could constitute the next minor site release. Sol adopts **application v0.3.0 — Reviewed Mathematical Playground** as the bounded release, retaining all existing security gates. This supersedes the temporary pause above. It does not claim all operational-hardening roadmap items or exhibit proof capability are complete.

Gyile answered **“All four passed”** for signed-in metric/definition/prompt/archive checks. Record this as maintainer-reported pilot acceptance, without inventing a deployed commit. Sol prepares the shared Cargo-driven release identity, current README/changelog and [v0.3.0 release record](RELEASE_0_3_0.md), then runs CI/Security and merges after success.

Next actions are: deploy the tested release revision if necessary; record health version 0.3.0 and Live State deployment commit; confirm the four pilot checks still pass; update the release record with that evidence. Then seek personal comfort/recall feedback and one permitted course-source proposal. Further feature work follows that evidence, rather than reopening the initial implementation. The wider audit/session-continuity/backup/contract gates and 2026-10-30 database expiry remain open.

### v0.3.0 live acceptance completed — 2026-10-03

Gyile reported the final commit deployed Live and playground tests passed, then explicitly confirmed health `status=ok`, health/Live State version **0.3.0**, and deployment commit `ae80a6d04b0753dd4f6bd6a90f75dc003ec37d3d`. Sol recorded this as maintainer-reported end-to-end acceptance in [the release record](RELEASE_0_3_0.md); no independent signed-in production observation is claimed. This supersedes the pending release gates above. The documentation-only acceptance record needs no deployment/retest.

The scoped application minor release is complete. Next development waits for Gyile's direction and evidence of eye comfort/recall benefit, then one permitted actual course-source proposal. Sol published and verified the application v0.1.0, v0.2.0 and v0.3.0 tags/release listings on 2026-10-04; see [tag provenance and future release rules](RELEASE_TAGS.md). Wider operational hardening and deferred exhibit proofs remain open. Future release closure includes publication and verification of its exact source tag.


### Mathematical Experiment Bench selected; documentation stop — 2026-10-04

Gyile prioritizes a useful tool for current mathematics work and immediate livelihood over more features competing for his attention. Sol records [design document version 1.0.0](../architecture/MATHEMATICAL_EXPERIMENT_BENCH_DESIGN.md). This is a design version, not application v1.0.0, an implemented feature or a new release. Application v0.3.0 and its published tags remain the accepted baseline.

The first proposed member bench compares ordinary and squared distance on X={0,1,2}. It shows exact finite axiom checks and the triangle counterexample 4 > 2, with a calm dark drawing, complete definition and one-click readable result/replay export. LaTeX remains the authoring source; already reviewed benches need no repeat upload or live AI request. Use existing catalog/archive and normal reviewed Git publication, preserving prior immutable packages. Personal results are ephemeral until deliberately downloaded; public publication is a separate reviewed action.

After Gyile explicitly resumes implementation:

1. Confirm one actual current-work question and eye comfort; adjust the bounded example if it does not help that work.
2. Review mathematical/source/rights specifications, using original synthetic material until course-source review is complete.
3. Implement a new metric package provisionally at `metric-experiment-bench/0.1.0`, deterministic engine, dark accessible controls, export and standalone bounded-data replay. No arbitrary formulas, code uploads, new account or provider dependency.
4. Verify mathematics, witness scope, malformed inputs/replay, exact hashes, unchanged old archives, keyboard/mobile/motion behavior and required CI/Security before merge.
5. Deploy and verify the actual running revision and bench/export workflow, assess usefulness, update evidence and publish/verify the chosen application minor tag. Stop expansion if the bench adds friction without answering the intended question.

Examination rehearsal, public demonstration/service features, proof automation and general imports are not dependencies or approved additions to this queue. No learning, income or wider security-roadmap completion is inferred from the design. Finish today's documentation and stop; no signup, Render deployment or fresh release tag is required.


## 11. Resolution Control recovery and next packets — 2026-10-08

Luna's branch `design/resolution-control-2026-10-08` added one design file in commit `a434801235ce4a9f2addb178e95f86b7e3033ea8`, directly from main `9e2eabf352c0f0c723eea46826129c5dbfc3fe92`. No application code, release tag or main-branch change occurred. No rollback is needed. Preserve the original branch/commit and integrate the reviewed design through `sol/resolution-control-integration` using the ordinary PR/check/merge process.

The [reviewed design, sections 16–17](../architecture/RESOLUTION_CONTROL_DESIGN.md#16-implementation-contract--sol-review-2026-10-08), defines owner authorization, completed-versus-verified evidence, exact buffer boundaries, transactional history/conflicts/idempotency, private report generation and activation/recovery gates. It supersedes any assumption that a member login alone or a temporary database makes the private pilot ready.

This takes priority over the previous bench queue at Gyile's latest instruction. Existing accepted v0.3.0 playground behavior and immutable packages remain the baseline. The bench is still a design, not discarded work. Resolution Control is proposed for **application v0.4.0**; this documentation integration is not that release.

| Packet | Reviewable outcome | Verification / stop boundary |
|---|---|---|
| Recovery/design integration | Luna provenance, reviewed contract, roadmap and handoff | Documentation consistency, CI/Security, merge; stop |
| Typed state/calculations (merged PR #42) | Bounded model, lifecycle, scope/evidence rules, precise buffers | Targeted unit tests including boundaries/missing times; CI/Security, commit/merge; stop |
| Persistence and private API (this packet) | Dedicated migrations, owner isolation, atomic/idempotent history, conflicts, report/export/restore | Synthetic PostgreSQL integration and authorization/failure tests, CI/Security; stop |
| Member workflow (next) | Dark focused action/ledger/unknowns/coverage and private report/recovery controls | Full synthetic browser workflow, keyboard/mobile/errors/privacy, CI/Security; stop |
| Hosted acceptance/release | Verified running revision and useful workflow; documented private activation status | Deployment/migration/session and restore evidence, Gyile feedback, scoped release/tag verification; stop |

Before private pilot onboarding, resolve the 2026-10-30 database expiry, demonstrate independent export restoration, durable owner/action audit and retention/deletion. These are concrete delivery gates, not a request to upload private data to this public repository. No new provider signup or paid AI is required by the design. If infrastructure needs a manual action, provide a specific runbook after the tested prerequisite work is complete.

Follow the checkpointed batch protocol: one coherent unit, ordinarily 1–4 commits, verify relevant gates, record branch/exact head/results/next unit, then stop. Gyile's `continue` starts the next packet. This replaces the older one-session progression for new development; historical checkpoints above retain their original meaning.


### Typed-core implementation checkpoint — 2026-10-08

The recovery/design packet merged through [PR #41](https://github.com/GyLiber/gyliber-command-center/pull/41) as `4173ffcb43032019447d89952b427a080cad725c`, preserving Luna's original commit after CI/Security success. Gyile then explicitly authorized end-to-end implementation under the batch protocol and designated Resolution Control as the next application minor release.

The current typed-core packet adds `src/lib.rs` and `src/resolution_control/` with bounded specs, guarded actions, scope/dimension/evidence transitions and precise controlled-clock schedules. See [design section 18](../architecture/RESOLUTION_CONTROL_DESIGN.md#18-typed-core-implementation-packet--2026-10-08) for concrete limits and conservative revision invalidation. Existing library dependencies are reused; time parsing/formatting features are enabled without changing the dependency versions. No routes, schema, registry entry or application version change yet.

The next packet is **persistence/API**, not another design or repeated core implementation: owner-filtered PostgreSQL schema, transactional private history, server identity/time, revision conflicts/idempotency, bounded report/export/restore and synthetic integration/authorization/failure tests. Before real pilot use, resolve database expiry and demonstrate recovery and retention/deletion. Ask Gyile for an explicit manual infrastructure action only when the tested prerequisite work exposes one; no manual action is required for the typed-core packet. Return an exact verified checkpoint and stop before advancing.


### Persistence/API implementation checkpoint — 2026-10-08

The typed-core packet merged through [PR #42](https://github.com/GyLiber/gyliber-command-center/pull/42) at `9785e74c7b79b3c118d7177b7c7ebb570c31a4b1`. Its exact tested head was `b89f185d80d770018bf37dea04ee4c75cac7565c`: [CI 37819305794](https://github.com/GyLiber/gyliber-command-center/actions/runs/37819305794) and [Security 37819305401](https://github.com/GyLiber/gyliber-command-center/actions/runs/37819305401) passed. Gyile's `continue` authorizes this distinct next packet.

This packet adds bounded command replay, migration 0003, stable GitHub-ID ownership, authenticated same-origin/CSRF endpoints, transactionally appended private history, revision/idempotency controls, private fixed-offset daily snapshots, checksummed data-only export/restore and deletion-generation barriers. See [design section 19](../architecture/RESOLUTION_CONTROL_DESIGN.md#19-persistenceapi-implementation-packet--2026-10-08) and [the operational contract](RESOLUTION_CONTROL.md). Synthetic PostgreSQL/HTTP tests exercise isolation, concurrency, failure, recovery and bounds. The implementation PR records exact-head repository gate evidence; a local run without a database is not persistence evidence.

Next on `continue`: the **member workflow packet** — register/protect the page; dark, keyboard/mobile capture and ledger/current action; complete scope/material/evidence/threat controls; same-snapshot private reports and deliberate export/recovery/delete; browser checks for the whole synthetic workflow and failures. Keep loading and uncertain saves explicit; refetch after acknowledgement; conflicts require review. Expose imported provenance and actual capacity limits. No automatic client messaging, scheduling, provider AI or executable import.

Keep feature activation disabled during backend preparation. No manual action is required from Gyile for this packet. Hosted acceptance follows the UI packet and must request concrete manual deployment/configuration actions only then. Resolve the 2026-10-30 storage expiry and prove a private independent backup plus latest deletion ledger can be restored before real onboarding. Application v0.4.0 and its tag await that end-to-end evidence. The existing locked `yoke-derive` 0.8.3 yank warning remains a separate dependency-maintenance item; this packet changes no dependency versions or audit policy.


### Smaller member-workflow packets — 2026-10-08

The API packet merged through [PR #43](https://github.com/GyLiber/gyliber-command-center/pull/43) at `b4567c14c615296a94c3e2f8a6a6cc6f9ff0e57a`, exact tested head `3ee25b248c3f3987f00410c9e99be8ecb1b91e22`. [CI 37829975848](https://github.com/GyLiber/gyliber-command-center/actions/runs/37829975848) and [Security 37829975775](https://github.com/GyLiber/gyliber-command-center/actions/runs/37829975775) passed, including 75 Rust tests with PostgreSQL 18, playground/browser and production-container checks.

At Gyile's renewed instruction about interface interruptions, split the larger member workflow into two reviewable packets. The current packet is a protected synthetic preview: resolution/commitment/action capture and guarded edit, exact/date-only/unknown controls, ledger and one manually selected Current Action, output references, visible server buffer observations, keyboard/mobile rendering and retained drafts. Uncertain saves offer only an explicit identical retry; stale editing drafts retain their original revision even after refresh. No optimistic saves, automatic action selection or embedded AI. The reserved Confidential registry entry becomes a preview link only when the feature/pool and current identity are available. Default activation remains disabled.

Next packet on `continue`: complete scope/dimension mapping/deployment, stress-test/verification/confirmation/reopening, threats, private history/daily report, export plus newest deletion ledger, bounded restore/purge controls and their synthetic browser scenarios. The protected preview is not yet the complete v0.4.0 workflow. Then a separate hosted acceptance/release packet verifies deployed identity, sessions, independent clean-database restoration, database expiry/disposable-pilot policy and Gyile's practical usefulness/comfort. Request manual actions only when those tested prerequisites are ready. No manual Render action is required now.

Browser tests exercise the real static files with a controlled synthetic API fixture. PostgreSQL/Rust tests independently verify the actual API and privacy boundary; do not describe the mock as hosted acceptance. Local Chromium download availability is an execution-environment constraint; exact-head CI provides browser execution and desktop/mobile review artifacts. Preserve GitHub commits/checkpoints after each packet; a chat rendering error is not evidence that repository changes were lost.

### Return plan after temporary stop — 2026-10-08

Gyile requested a temporary stop for today after documentation. The capture/Current Action preview is merged through [PR #44](https://github.com/GyLiber/gyliber-command-center/pull/44), main `2f3e5caecf15da55129ab7882902c5dd8a13409f`; tested head `e93d3370b1aed6632d08ea7b62d7f7a83b6fbaf1`. [CI 37835663960](https://github.com/GyLiber/gyliber-command-center/actions/runs/37835663960) and [Security 37835663898](https://github.com/GyLiber/gyliber-command-center/actions/runs/37835663898) passed. The merged/tested tree is identical. All 77 Rust, 12 Node and 4 browser tests passed; container/security gates and synthetic desktop/mobile review passed. The [handoff](../governance/DEVELOPMENT_HANDOFF.md#current-temporary-stop--2026-10-08) records the verification limits.

To keep the remaining interface work bounded, the previously planned evidence/report/recovery packet is now split at useful workflow boundaries:

| Next packet | Reviewable outcome | Verification and stop boundary |
| --- | --- | --- |
| A — Evidence, readiness and threats | Member controls for scope/dimensions, material mapping/deployment, stress-test/verification evidence, explicit readiness confirmation/reopening and blocking threats. Preserve unknowns and distinguish output completion from verified preparation. | Synthetic browser workflow through readiness and invalidation; real API tests where behavior changes; keyboard/mobile, retained drafts, conflicts/retries and privacy checks; appropriate CI/security gates; update documents, commit and stop. |
| B — Private reporting and recovery | History and daily report derived from server events; explicit private preview/download; export with the newest deletion ledger; bounded restore/purge with deliberate confirmations and generation-change handling. No automatic report publication. | Report boundaries and empty days, no duplicate history, uncertain operations, isolation and session-loss clearing; export/restore/deletion-barrier scenarios; review screenshots and appropriate CI/security results; update documents, commit and stop. |
| C — Hosted acceptance and v0.4.0 release | Demonstrate the complete synthetic workflow on the deployed revision, identity/session continuity, independent clean-database restoration with latest deletion ledger, and Gyile's usefulness/eye-comfort acceptance. Close the scoped release record and publish/verify its exact tag only after acceptance. | Request concrete manual deployment/configuration or acceptance actions from Gyile when their tested prerequisites are ready. Resolve temporary PostgreSQL expiry on 2026-10-30 and document durable storage or an explicitly disposable pilot before any real onboarding. Record evidence or a genuine blocker, then stop. |

On each `continue`, first inspect current main, open PRs, this handoff and the relevant source/design; choose one packet on a short-lived branch. Do not replay completed work or silently begin the following packet. If a packet grows beyond a coherent reviewable outcome, establish a tested sub-checkpoint and document its remainder. Record branch, exact tested head, merged main if applicable, checks and next unit in GitHub and return control to Gyile.

No manual action is required at this temporary stop. Keep `RESOLUTION_CONTROL_ENABLED` disabled and actual private records out of public fixtures. Application v0.3.0 and historical tags remain unchanged. Mathematical Experiment Bench remains queued after Resolution Control; unrelated dependency work is outside these packets. Documentation-only closeout requires no Render deployment or hosted retest.


### Packet A complete; next Packet B — 2026-10-08

[PR #46](https://github.com/GyLiber/gyliber-command-center/pull/46) merged the member evidence/readiness/threat interface at `e170e744bb6bdd8b2ba0532e5aa789c211661435`. Exact tested head `fa9524e65a444ab6e1207b0047bbc5ea7dfa9116` passed [CI 37843722795](https://github.com/GyLiber/gyliber-command-center/actions/runs/37843722795) and [Security 37843722800](https://github.com/GyLiber/gyliber-command-center/actions/runs/37843722800): 77 Rust, 14 Node, 6 browser tests and production/security gates. Browser tests use a controlled fixture; no hosted acceptance, private onboarding or personal comfort claim follows. The `playground-visual-review` artifact is archived in CI. Source packages and v0.3.0 release/tag are unchanged. Feature flag stays disabled.

**Next single bounded development packet (B):** Connect existing protected API endpoints to private paginated history, daily report preview/download with explicit date/UTC offset and cutoff, JSON export plus separately retrieved latest deletion-ledger metadata, deliberate owner-authorized purge and empty-workspace restore with confirmation. Show operation outcome uncertainty, imported provenance, rotation/generation conflicts, download custody and session-loss clearing. Test exact historical/empty-day reports, no duplicate events, tampered or stale restore/deletion ledgers and owner isolation with synthetic browser scenarios and existing PostgreSQL integration. Keep the newest deletion ledger separate from the backup so deleted data are not silently resurrected. No automatic publishing or private record fixtures. Stop after exact-head CI/Security, review and documentation; **Packet C** alone governs hosted acceptance, recovery demonstration, database-expiry resolution and v0.4.0 release/tag.


### Packet B — private reporting/recovery implementation, 2026-10-09

The branch `feat/resolution-private-report-recovery` implements the existing API's member-facing paged history, explicit-date/fixed-offset private daily report preview/download, paired export and newest independent deletion-ledger downloads, bounded empty-workspace restore and confirmed purge with retained latest receipt. Browser-side retries remain identical/idempotent; session loss clears private views. This is implementation awaiting exact-head CI/Security and merge, **not** hosted acceptance. See the [operations contract](RESOLUTION_CONTROL.md#member-packet-b--private-reports-and-recovery-controls-2026-10-09). No feature activation, new persistence, migrations or version/tag changes. Next only after this verified batch: Packet C host-side acceptance, actual private recovery evidence, storage-expiry decision and release gating. Stop rather than silently starting it.

### Verified Packet B and next Packet C — 2026-10-09

PR #48 merged the private history/report/recovery interface to `main` at `d389d718f61702b966caa3d957542861502641e6`. Verified implementation head `7074585665efaf97343bf5cbb76f4dc9bddce4e2` passed [CI 37884031647](https://github.com/GyLiber/gyliber-command-center/actions/runs/37884031647) and [Security 37884031664](https://github.com/GyLiber/gyliber-command-center/actions/runs/37884031664), including 77 Rust, 17 Node and 9 synthetic browser tests, container and security gates. No production activation or v0.4.0 release is claimed. **Next sole packet: C — hosted signed-in end-to-end acceptance, independent newest-ledger recovery/deleted-backup rejection, 2026-10-30 PostgreSQL expiry decision and Gyile's usefulness/eye-comfort review; release/tag only after those gates pass.** No manual action is required to close this documentation packet.
