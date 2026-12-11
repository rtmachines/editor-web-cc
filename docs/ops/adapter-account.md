# Adapter account guide

This guide gives the steps to set up, restore, and roll back the account of an adapter.
An adapter is a program that reports the state of machines to the recipe editor and loads approved recipes into PLCs.
The rules behind the steps are in ADR-0227, ADR-0109, ADR-0202 (q), and ADR-0083 (c).
Replace each value in angle brackets or in capital letters.
The examples use the placeholders `recipe.example`, `plc-line1`, and `M12`.

**Contents**

- [Before you start](#before-you-start)
- [Create the account](#create-the-account)
- [Give the adapter the plant CA](#give-the-adapter-the-plant-ca)
- [Open TCP port 443](#open-tcp-port-443)
- [Make a machine code live again](#make-a-machine-code-live-again)
- [Restore the database](#restore-the-database)
- [Roll back the code](#roll-back-the-code)
- [Related](#related)

## Before you start

The adapter needs these items:

- The host name or address of the editor. The examples use `recipe.example`.
- The certificate of the plant CA that signed the certificate of Caddy.
- The login and the password of an account with the role `ExportClient`.
- A route from the adapter host to TCP port 443 of the editor.

One account serves one adapter. A person and an adapter never share one account.
The role `ExportClient` holds the permissions `VersionExport` and `MachineLinkReport`.
The same account therefore reads the export routes and calls the routes under `/adapter/v1/`.
The adapter uses HTTP Basic on every request. It never uses the session cookie.

## Create the account

An Administrator creates the account. The role of an account cannot change to `ExportClient` or from `ExportClient`.

1. Log in to the UI as an Administrator.
2. Open `/users/new`.
3. Enter the login of the adapter, for example `plc-line1`.
4. Select the role `ExportClient`.
5. Submit the form.
6. Copy the generated password from the page.
7. Store the password in the secret store of the adapter host.
8. Enter the login and the password into the configuration of the adapter.

The page shows the password once.
The system does not set `must_change_password` for this account.
To rotate the password, follow the section "Rotate the password" of the [transfer client guide](transfer-client.md#rotate-the-password).

## Give the adapter the plant CA

Caddy uses a certificate of the plant PKI. A public CA did not sign it.

1. Ask the operator for the certificate of the plant CA.
2. Copy the certificate to the adapter host in PEM form.
3. Give the path of the file to the HTTP library of the adapter.
4. Enter an `https://` address with the default port 443 into the configuration.
5. Do not disable the certificate check.

The HTTP site of Caddy answers each path under `/adapter/` with `403` and no redirect.
An adapter with an `http://` address therefore fails on its first request.

## Open TCP port 443

1. Find the address of the adapter host.
2. Permit TCP port 443 from that address to the editor host in the plant firewall.
3. Open no other port for the adapter.
4. From the adapter host, run the command below. Replace the password variable with the stored password.

```bash
curl --fail-with-body --cacert plant-ca.pem \
  --user "plc-line1:${ADAPTER_PASSWORD}" \
  "https://recipe.example/export/v1/machines/M12/recipes"
```

5. Check that the answer has the status `200`.

If the connection fails, the cause is the route, the firewall, or the CA file.
When a plant device stands in front of Caddy, follow the section "A plant device in front of Caddy" of the [runbook](runbook.md#a-plant-device-in-front-of-caddy).

## Make a machine code live again

A machine code can return after the system archived the old machine. The new machine then has no link row.
A late report of the old PLC can therefore bind to the new machine.
The configuration of each adapter binds each machine code to its PLC. Update that configuration before the code goes live.

1. Stop the adapter that holds the old binding of the code.
2. Open the configuration of that adapter.
3. Change the PLC address of the code to the address of the new PLC. Delete the code if that adapter does not serve it.
4. Do the same for every other adapter that lists the code.
5. Start the adapters again.
6. Ask a user with the permission `MachineManage` to create the machine with the reused code.
7. Open the page of the new machine. Check that the panel shows a report time after the first report.

A wrong adapter configuration can still bind a report to the wrong machine. Check each address twice.

## Restore the database

A restored database can lack a request that an adapter still executes. The adapter then sends reports for a claim that the database does not know.
Stop every adapter before the restore. Compare the adapter, the machine, and the database before the first claim.

1. Tell the persons with the permission `RecipeLoadRequest` to request no load until the end of this section.
2. Stop every adapter on its host. Check that no adapter process runs.
3. Check that no load runs on a PLC. Wait for a running load to end, or stop it on the HMI.
4. Run the section [Restore into production](runbook.md#restore-into-production) or [Recover from the WAL archive](runbook.md#recover-from-the-wal-archive).
5. Run `docker compose ps`. Check that `app` shows `healthy`.
6. Start every adapter again.
7. Wait for `stale_after` plus one `report_interval`. The defaults are 30 s and 10 s, so wait 40 s.
8. For each machine, read the loaded recipe from the adapter log or from the PLC. Write down the reference, the version, and the hash.
9. For each machine, open the machine page. Read the loaded recipe, the active request, and the last finished request of the panel.
10. Run the query below. It lists each request in the stored state `pending` or `claimed`.

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code, load_request.id, load_request.state, load_request.requested_at,
       load_request.claimed_at, load_request.result_deadline
FROM load_request
JOIN machine ON machine.id = load_request.machine_id
WHERE load_request.state IN ('pending', 'claimed')
ORDER BY machine.code;
SQL
```

11. For each machine, compare the results of steps 8, 9, and 10. Use the two cases below to read the difference.
12. Tell the persons that they can request a load again only after every machine has an equal result.

Case 1: the restore point is before a claim.
The database holds the request in the state `pending`, or in no later state.
The adapter claimed the request and may have written to the PLC.
A restored `pending` request is always effectively `expired`, because `claim_timeout` is shorter than any restore.
The PLC can therefore hold the recipe of the request while the page shows no load.
Compare the hash of the PLC with the hash of the approved version.
If the PLC holds the requested recipe, write the result into the change log of the site. Do not request the same load again.
If the PLC holds another recipe, request a new load only after a check of the machine.

Case 2: the restore point is before a request.
The database holds no request, but the adapter may still execute a claim of it.
The report of that adapter names the claim, and the answer holds the id in `claim_lost`. The adapter then stops that claim.
Check the PLC as in case 1 before you request a load.

In both cases, the PLC interlock makes the final decision on each load.

## Roll back the code

This section gives the steps of two rollbacks of the image only:

- A rollback from 0.10.0 to 0.9.0 uses step 1 and step 11 (ADR-0234 (g)). Its two counts are in the runbook subsection [Counts of a rollback to 0.9.0](runbook.md#counts-of-a-rollback-to-090).
- A rollback from 0.9.0 to 0.8.0 uses steps 1 to 10. The runbook keeps it as the reference of ADR-0229 (ADR-0234 (h)).

A rollback from 0.10.3 uses no step of this section (ADR-0246 (g)). Each adapter keeps its route.

A rollback from 0.10.2 uses no step of this section (ADR-0242 (g)). Each adapter keeps its route.

A rollback from 0.10.1 to 0.10.0 uses no step of this section (ADR-0238 (g)). Each adapter keeps its route.

A rollback from 0.9.0 to 0.8.0 is possible only when three counts are 0. This guide gives the count of the seven new audit actions of ADR-0227.
The runbook section "Roll back on the newer schema" gives the other two counts (ADR-0229 (g)).
Release 0.8.0 reads an unknown audit action as corrupt.
If a count is not 0, roll forward or restore the `_premigrate` set (ADR-0229 (j)).
The tables `machine_link_state` and `load_request` stay. No rollback deletes them.
Follow the path "Roll back on the newer schema" of the [runbook](runbook.md#roll-back-on-the-newer-schema) and add the steps below.

1. Stop every adapter on its host. Check that no adapter process runs.
2. Run `docker compose rm -s -f app` to delete the container of `app`. No user can then request a load.
3. Run the query below. It counts the audit entries of the seven new actions.

```bash
docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT count(*) AS load_entries
FROM audit_log
WHERE audit_log.action IN (
  'RecipeLoadRequested', 'RecipeLoadCancelled', 'RecipeLoadReleased', 'RecipeLoadClaimed',
  'RecipeLoadSucceeded', 'RecipeLoadFailed', 'RecipeLoadExpired'
);
SQL
```

4. Write the result into the [change log of the site](runbook.md#change-log-of-the-site).
5. Get the other two counts from step 3 of [Roll back on the newer schema](runbook.md#roll-back-on-the-newer-schema).
   Start the previous `app` only when all three counts are 0 (ADR-0229 (g)). Use the command below with the previous tag.

```bash
RECIPE_VERSION=<previous tag> docker compose up -d --no-deps app
```

6. Give the previous tag only to `app`. Every other service keeps the new tag. This includes the image `recipe-pgtools` of the newer schema (ADR-0083 (c)).
7. Keep the adapters stopped while the previous `app` runs.
8. If a count is not 0, do not start the previous `app` on the newer schema. Select one path of step 9 (ADR-0229 (j)).
9. To roll forward, run `docker compose up -d --no-deps app`. Then fix the fault in a newer release.
   To go back to 0.8.0, follow [Roll back with the _premigrate set](runbook.md#roll-back-with-the-_premigrate-set). The restore loses every write since the dump.
10. Start the adapters again only after `app` of a release with the adapter routes runs.
11. In a rollback from 0.10.0 to 0.9.0, keep each adapter stopped until `app` of 0.9.0 runs.
    Release 0.9.0 has the routes under `/adapter/v1/` and the v1 connection route. It has no v2 connection route (ADR-0232).
    Before an adapter starts again on 0.9.0, set it back to the v1 connection route (ADR-0234 (g)).
    Else keep the adapter stopped until a release with the v2 connection route runs.

Release 0.8.0 has no routes under `/adapter/v1/`.
Keep the writers stopped until the previous image starts. The writers are the adapters and the persons with the permission `RecipeLoadRequest`.

## Related

- [ADR-0227](../adr/0227-adapter-link.md): Adapter link of the machines
- [ADR-0229](../adr/0229-upgrade-path-from-release-0-8-0.md): Upgrade path from release 0.8.0, item (j) amends the rule of the rollback count
- [ADR-0232](../adr/0232-connection-document-v2.md): Connection document v2, the v2 connection route that release 0.9.0 does not have
- [ADR-0234](../adr/0234-upgrade-path-from-0-9-0-to-0-10-0.md): Upgrade path from release 0.9.0, item (g) gives the adapter step of a rollback to 0.9.0
- [ADR-0238](../adr/0238-upgrade-path-from-0-10-0-to-0-10-1.md): Upgrade path from release 0.10.0, item (g) says that a rollback to 0.10.0 has no adapter step
- [ADR-0242](../adr/0242-upgrade-path-from-0-10-1-to-0-10-2.md): Upgrade path from release 0.10.1, item (g) says that a rollback to 0.10.1 has no adapter step
- [ADR-0246](../adr/0246-upgrade-path-from-0-10-2-to-0-10-3.md): Upgrade path from release 0.10.2, item (g) says that a rollback to 0.10.2 has no adapter step
- [ADR-0109](../adr/0109-export-api-for-transfer-clients.md): Export API for transfer clients with HTTP Basic
- [ADR-0202](../adr/0202-string-encoding-of-a-machine.md): String encoding of a machine, item (q) gives the rule of the rollback count
- [Transfer client guide](transfer-client.md): the four export routes and the rotation of a password
- [Runbook](runbook.md): restore, rollback, change log, and a plant device in front of Caddy
