# kampay

Unofficial; not affiliated with KAM Technologies or any billing company
whose patients it reads bills for.

`kampay` is a read-only command line for a patient's own medical bills on
KAM Technologies' Patient Payment Center
(`https://paymentcenter.kamtechnologies.com`), the payment site several
medical billing companies send their patients to. It is meant to read what
the site shows a patient about their account and write it for a personal
medical-records store. It never pays, schedules or cancels a payment,
stores a card, or changes anything on the account.

Status: placeholder. This release has the standard surface only (`config`,
`info`, `completions`, `self-update`). The readers are not built yet: the
site's lookup needs a statement's account number and access code to map it
against, and `docs/api.md` records what is known so far. No command signs in
or sends a request to the site.

## Who it is for

Anyone whose medical bill sends them to `paymentcenter.kamtechnologies.com`
to look up or pay an account. The billing company is a local setting:

```sh
kampay config set biller "<the billing company on your statement>"
kampay config show
```

## Install

```sh
cargo install --git https://github.com/own-your-health/kampay-cli --locked
```

Or `make install` from a clone (it signs the binary with the family's
development identity when one is set up).

## Commands

| Command | What it does |
|---|---|
| `config path`, `config show`, `config set <KEY> <VALUE>`, `config unset <KEY>` | The local settings; `biller` is the one key |
| `info` | Machine-readable capabilities (`cli-info/v1`) |
| `completions <SHELL>` | A shell completion script |
| `self-update` | Update to the latest release from GitHub |

Every command takes `--json`. Exit codes: 0 ok, 2 usage, 3 auth, 4 not
found, 5 upstream, 6 confirmation required.

## License

AGPL-3.0-only.
