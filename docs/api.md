# The Patient Payment Center

KAM Technologies' Patient Payment Center,
`https://paymentcenter.kamtechnologies.com`, is the payment site for
patients of the medical billing companies that use KAM's software. It
publishes no API and no developer program.

## What the site shows (public pages)

- `/`: "Patient Payment Center is the payment portal for patient
  accounts.net", with a link to `https://PatientAccounts.net/`.
- `/guest`, "Pay as Guest": a form posted to `/Guest` with three fields,
  `AccountNumber`, `AccessCode` and `DoB` (date of birth, `mm/dd/yyyy`),
  and a "Look Up" button. The account number and access code come from the
  patient's statement.

`https://patientaccounts.net`, KAM's older patient portal (an account
number or log-on id and a password, at `/Auth`), answers with a TLS
certificate that expired on 2025-05-01. A client that checks certificates,
as this one does, cannot reach it; it is not a route.

## Route decision

| Route | Decision |
|---|---|
| A published API or FHIR endpoint | None exists |
| `patientaccounts.net` sign-in | Not usable: expired certificate |
| `/guest` lookup with the statement's account number, access code and date of birth | The candidate. To map once a statement is at hand: what the lookup answers (balance, visits, charges, payments, statements), whether it is HTML or JSON, how long it lasts, and where the payment path begins, which the readers never enter |

## Status

No reader is built. The `/guest` lookup has not been submitted: it needs a
real statement's account number and access code. Until then `kampay` has
the standard surface only.

## Traps

- The lookup sits on the payment path. A reader stops at what the lookup
  shows; it never follows a pay or plan link and never posts a payment
  form.
