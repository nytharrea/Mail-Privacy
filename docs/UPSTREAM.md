# Upstream Relationship & API Compatibility

## Sources of Truth

- **This Android client repository:** <https://github.com/nytharrea/Mail-Privacy>
- **Official Mailx server repository:** <https://github.com/ivpn/mailx> (`GPL-3.0`)
- **Official Mailx service:** <https://mailx.net/>

Mailx for Android is an **independent, unofficial client** built against the Mailx HTTP API (`https://mailx.net` by default, or any compatible self-hosted instance). It is not affiliated with or endorsed by IVPN.

---

## Git Remote Policy

Keep `upstream` as a read-only API reference — **never merge `ivpn/mailx` into this Android repository**, as upstream contains the Go API, Vue web app, mailserver, and browser extension rather than Android source code.

```bash
FORK_URL="https://github.com/nytharrea/Mail-Privacy.git" ./scripts/setup-git-remotes.sh
git remote -v
git fetch upstream main
```

`scripts/setup-git-remotes.sh` sets `origin` to `nytharrea/Mail-Privacy`, points `upstream` to `https://github.com/ivpn/mailx.git`, disables pushes to `upstream`, and never performs merges or rebases.

---

## API Compatibility Rules

When updating `crates/mailx-network` or `crates/mailx-application` to track upstream API changes:

1. **Typed contracts:** Prefer explicit Serde request/response structs over untyped JSON maps so schema drift fails loudly in unit tests.
2. **Error classification:** Distinguish authentication failure (`401`), step-up requirement (`80001`), authorization / Access Key Lite restrictions (`403`), validation errors (`400`/`422`), rate limiting (`429`), server failures (`5xx`), and network errors.
3. **Safe retries only:** Never blindly retry non-idempotent mutations such as alias creation.
4. **Sanitized fixtures:** Add regression fixtures for both success and error responses using synthetic test data only — never real account tokens or emails.
5. **Upstream review checklist:** Verify auth & token lifecycle, alias CRUD/pause/pin/restore/forget, recipients & PGP, custom domains & DNS checks, rules & blocklist, reverse-alias formats, and security advisories. Record the reviewed upstream commit SHA in the PR description.
