# Security

Report a vulnerability privately through GitHub's "Report a vulnerability"
(Security tab), not in an issue.

## What kampay touches

- This release contacts no server except GitHub, for `self-update`. No
  command sends a request to the Patient Payment Center yet.
- It stores no credential. Its one file is the config
  (`~/.config/kampay/`), holding the `biller` name the user sets.
- It never pays, schedules or cancels a payment, stores a card, or changes
  anything on an account. When the readers are added, the site's lookup is
  read and no payment form is ever submitted.
