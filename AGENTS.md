# AGENTS.md — kampay-cli

`kampay` is a read-only CLI for a patient's own medical bills on KAM
Technologies' Patient Payment Center (`https://paymentcenter.kamtechnologies.com`).
It conforms to piekstra-cli/1, on the `pk-cli-*` crates from
[cli-common](https://github.com/piekstra/cli-common).

This release is a placeholder: `config`, `info`, `completions` and
`self-update`. The readers wait on a statement to map the site against
(`docs/api.md`, *Status*).

## Layout

| File | Owns |
|---|---|
| `src/main.rs` | the clap tree, dispatch, `config` (the `biller` key), `info`, `completions`, `self-update` |
| `tests/cli_surface.rs` | every `--help`, exit codes, the `--json` error, `info`, `config`, `NO_COLOR` |
| `tests/no_personal_data.rs` | the personal-data shape scan over tracked files |
| `docs/api.md` | the site: its hosts, what it asks for, the route decision so far |

## Rules

- Read-only. The CLI never pays, schedules or cancels a payment, stores or
  changes a payment method, enrolls in a plan, changes contact or
  paperless settings, or disputes a charge. The site's lookup is a payment
  path: the readers stop at what it shows and never submit a payment form.
- No personal data in anything tracked: code, docs, fixtures, commit
  messages, pull requests, issues. No billing company is named in the
  repository; it is the user's `biller` setting. Fixtures are synthetic,
  written from the site's public contract alone, never from a real answer's
  values or scenario.
- Credentials and session cookies are never printed, logged or passed in
  argv; they live in the OS keychain.
- Tests, `make verify` and CI never read the real keychain and never send a
  request to the site.
- A Claude session is not an outside service: these rules hold for it as
  for any contributor.

## Checks

`make verify`: fmt-check, clippy with warnings denied, the tests, and the
smoke test, all offline.
