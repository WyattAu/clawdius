# link-grab

Grab every contact link and email address from a company/building website — the Clawdius-side front door of the contact-discovery pipeline. Output feeds `ops/linkgrab_ingest.py` on the server, which SMTP-verifies and boards.

## When to use

- "grab links from <domain>" — the contact-discovery sweep for that site
- After the name-scrape finds zero published emails (JS-rendered shells, small consultancies)
- Anywhere the funnel needs doors: buildings, operators, suppliers, trade contacts

## The workflow

For the given domain, fetch these pages (in order, 1-2s politeness between):
`/`, `/contact`, `/about`, `/team`, `/impressum`, `/legal`, `/support`

From each page's HTML **and** rendered text, extract:

1. **mailto: links** — `href="mailto:..."` (highest value: published directly)
2. **Plain emails** — regex `[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}` on the raw HTML AND the decoded text (obfuscated emails: `name [at] domain`, `name (at) domain dot com` — decode then match)
3. **Contact-page links** — hrefs containing contact/about/team/impressum (for a second-pass fetch)
4. **Social links** — linkedin.com/company, facebook.com/business, instagram (record, don't scrape)

Filter out: images/tracking pixels (`.png/.jpg/.gif` in the local part), `noreply/no-reply/sentry/wixpress/example`, the site's own webmaster emails, and any email on a DIFFERENT domain than the target (record separately as `external_emails` — they can be suppliers/partners).

## Output (JSON)

```json
{
  "domain": "example.com",
  "emails": ["jane@example.com"],
  "external_emails": ["partner@other.com"],
  "contact_links": ["https://example.com/contact"],
  "socials": ["https://linkedin.com/company/example"],
  "pages_fetched": 7
}
```

## Politeness

One fetch per page, 1-2s between, max 8 pages per domain. Never POST.
Respect a 403/robots refusal: report it, don't retry — record the block
and move on (the site said no).

## Handoff

Save the JSON to the clipboard or a file and hand it to
`ops/linkgrab_ingest.py` on the server — it SMTP-verifies each email
(in-house probe), boards the deliverable ones with
`linkgrab:<domain>:<date>` provenance, and never persists a domain that
failed the catch-all discrimination.
