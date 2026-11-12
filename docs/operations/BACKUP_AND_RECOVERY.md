# Backup and Recovery Baseline

## Command Center provider incident — 2026-11-12

The former Render free PostgreSQL 18 instance `dpg-dauc350u01pc73elguf0-a` is suspended after its recorded expiry `2026-10-30T08:00:20Z`; the web service logs show its old hostname no longer resolves. The service cannot start its PostgreSQL session store and must not fall back to memory in production. The current recovery/migration procedure is documented in [Command Center PostgreSQL recovery and Neon migration](NEON_DATABASE_MIGRATION.md). Use a separate dedicated Neon free project for Command Center; do not reuse `gyliber-mobile-systems-lab`. The maintainer previously reported retaining both the workflow backup and the separate newest deletion ledger. Restore only through the authenticated recovery UI after schema initialization; never commit either export or insert the records directly with SQL. No paid database or infrastructure is authorized.

## Objective

A laptop failure, hosting failure, accidental deletion, compromised account or storage-provider outage must not destroy GyLiber's irreplaceable information.

## Recovery model

The eventual production design must separate:

1. primary application storage
2. independent backup storage
3. source/configuration recovery
4. secret/key recovery
5. documented restoration procedures

## Minimum controls for critical data

- encrypted backups
- versioning/retention
- credentials separated from application credentials
- monitoring for failed backups
- independent provider or failure domain where justified
- documented RPO
- documented RTO
- scheduled restore exercises
- evidence that the last successful restore is usable

## v0.1

No critical company archive is stored. Session state is transient and is not treated as a durable backup problem.

## Before Critical data onboarding

Create and approve:
- backup architecture
- encryption/key ownership model
- retention policy
- restore runbook
- restore test evidence
- account-recovery plan
- failure-domain strategy

A backup that has never been restored is an assumption, not verified recovery capability.


## Resolution Control development boundary

The proposed v0.4.0 module adds a private data-only workflow export plus a separate newest deletion ledger; see [its exact recovery and retention procedure](RESOLUTION_CONTROL.md#recovery-deletion-and-retention). A workflow backup alone cannot preserve deletions made after that backup. Restore into an empty migrated workspace requires current authenticated ownership, validated command replay and an explicit review of the latest independently retained ledger. Imported records are labelled user-supplied claims. Sessions and secrets are not in these exports.

The backend packet does not establish hosted backups, automatic encryption, RPO/RTO, private activation or permanent storage. Keep synthetic operation until the member workflow and hosted acceptance gates are complete. Resolve the temporary Render PostgreSQL expiry on 2026-10-30 before depending on it for a private pilot.
