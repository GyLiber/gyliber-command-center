# Command Center PostgreSQL recovery and Neon migration

**Incident opened:** 2026-11-12  
**Application baseline:** v0.4.0; maintenance remains on the v0.4.x patch line.  
**Target host:** Render web service `srv-dau0307lot8c7395m6vg` in Frankfurt.  
**Target database provider:** a dedicated Neon PostgreSQL project, free plan only.

## Confirmed outage cause

The Command Center's former Render PostgreSQL instance `dpg-dauc350u01pc73elguf0-a` was a free PostgreSQL 18 instance. Render reports it as **suspended** with the billing suspender after its recorded expiry, `2026-10-30T08:00:20Z`.

On 2026-11-12, the Render web service continued to have its last application deployment recorded as `live`, but its process repeatedly exited during PostgreSQL session-store initialization. Application logs report:

- `unable to connect to PostgreSQL session store`
- `failed to lookup address information: Name or service not known`

The failure is therefore a missing/unresolvable old database endpoint, not a new application feature defect. The app deliberately refuses to start production with an in-memory session store.

## Target architecture and constraints

- A dedicated Neon project/database for Command Center is now provisioned: project `gyliber-command-center` (`polished-art-75814758`), PostgreSQL 18, Neon Free plan, Frankfurt / AWS `eu-central-1`. Its production branch is `production` (`br-autumn-wind-b9et54i3`), database `gyliber_command_center`, role `command_center_app`.
- Its read-write endpoint is `ep-polished-firefly-b9j1mq8g`, with direct host `ep-polished-firefly-b9j1mq8g.c-7.eu-central-1.aws.neon.tech`. Do not reuse the existing `gyliber-mobile-systems-lab` project/database; it belongs to another application.
- Keep the Render web service on its current free plan. No paid database, paid compute, or paid add-on is authorized.
- Keep the single application secret `DATABASE_URL` in Render's service environment, never in GitHub, documentation, logs, or client-visible output.
- Use the Neon **direct** PostgreSQL connection URL for this service. The project's connection pooler is disabled. Neon initially returned a `-pooler` hostname anyway; Render could not resolve that host and the first environment-change deployment failed. Use the direct host above, not the `-pooler` hostname. Startup applies DDL migrations; the service already uses one bounded SQLx pool (maximum five connections), so a second transaction pooler is unnecessary for this single-instance service.
- Production SQLx connections to `.neon.tech` hosts now use Rustls with platform-native CA roots and enforce `PgSslMode::VerifyFull` (TLS, trusted CA and hostname verification). Local PostgreSQL smoke tests and non-Neon development endpoints retain their configured SSL mode. Neon connection strings may include `channel_binding=require`; SQLx 0.9 does not expose that libpq URL option, so the application removes that one unsupported query parameter and logs a warning. Hostname-verified TLS remains mandatory.
- `render.yaml` declares `DATABASE_URL` as `sync: false`; set its actual value only in the Render Dashboard Environment page.

## Schema initialization

At startup, the application connects using `DATABASE_URL` and runs its existing schema initialization:

1. `migrations/0001_sessions.sql`
2. `migrations/0002_math_playground.sql`
3. `migrations/0003_resolution_control.sql`

These migrations create the application tables in the new empty database. They do **not** reconstruct the old 16-commitment private workspace.

## Private data recovery — required after service startup

The maintainer previously reported retaining both:
1. the latest Resolution Control workflow backup JSON; and
2. the separate newest deletion-ledger JSON.

Keep both files private and outside GitHub, Render environment variables, issue comments and logs. Do not ask the maintainer to publish them.

After the new database is initialized and the member route is available, restore through the existing authenticated Resolution Control recovery interface into the new empty workspace, selecting the workflow backup **and** the separate latest deletion ledger. Review the interface's validation and confirmation before submitting. Do not use direct SQL inserts, a fabricated ledger, an older deletion ledger, or a reset/purge of the old database.

The prior database is currently suspended and its DNS endpoint no longer resolves. Do not assume it can be resumed or that its contents remain accessible. The independently retained export pair is the known owner-held recovery input. If either file is missing or rejected, stop and investigate; do not bypass the deletion barrier.

Sessions are not migrated. The maintainer must sign in again after the database switch. Verify the restored workspace shows the expected 16 commitments, including the distinct internal/preferred target label; do not convert that target into an official deadline.

## Deployment runbook

1. Finish the exact-head GitHub CI and Security checks for PR #65, review the generated lockfile, and merge the patch.
2. Retrieve the PostgreSQL connection URL for role `command_center_app`; retain the password privately. Ensure its host is the direct endpoint above (not `-pooler`). Keep TLS enabled (`sslmode=require`); the runtime removes SQLx's unsupported `channel_binding` query option and enforces hostname verification for production Neon connections.
3. Replace only Render's `DATABASE_URL` secret with the direct Neon URL. Preserve every other service variable. The previous value used the disabled pooler hostname and must not be retained.
4. Confirm the environment change has triggered a deploy; if it has not, explicitly trigger one because Render auto-deploy is disabled.
5. Verify Render reports the new deployment live, startup logs show successful PostgreSQL connection and all three schema initializations, and `/api/health` reports version/status.
6. Test the live login initiation/session persistence and protected Resolution Control routes. The maintainer must then complete GitHub sign-in and restore both private exports through the protected UI.
7. Have the maintainer verify the expected 16 commitments, search/filter, and deadline/target distinction. Only after owner acceptance, prepare and publish patch release **v0.4.1**. Do not move to a new minor feature line.

## Current blocker and stop conditions

The dedicated free Neon project and PostgreSQL 18 database are provisioned, and the Neon SQL API has verified connectivity. Render's `DATABASE_URL` was initially set to the disabled pooler hostname; the resulting deployment failed DNS resolution. The corrected direct-host secret must be applied after PR #65 is merged. The PR is still under CI/Security verification. No private data has been restored. Sessions are not migrated. The owner-held workflow backup and separate newest deletion ledger remain the only approved restore inputs.

Stop if Neon free-plan provisioning requires payment, if the region cannot be selected without a paid tier, if the saved backup/ledger pair is rejected, or if the restored workspace differs from the expected records. Do not delete the suspended Render database or alter any other application's Neon project.
