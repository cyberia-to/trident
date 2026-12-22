# trident.pink — the landing

One screen of the doors' family (nox.band, joy.technology, cy.army and the others): the pitch, three facts, the
links and the ladder of soft3, in pink, with Trisha beside the copy. `index.html`, `fonts/`, `favicon.svg` and
`robots.txt` are built by the apparatus (`apparatus/sites/doors/build.py`, the `trident.pink` door) and copied
here; edit the door there, not this file. The media stay here.

The proof is stated as measured on the 0.4 line — 16 to 64 KB, 0.05 to 1.1 s on a laptop, verified in under a
third of a second (`soft3/audit/proof-latency-2026-10.md`). The page before 2026-11-19 led with "3 ms · 2.2 KB",
which was the public execution certificate of 0.3.0 and no proof size.

The page no longer plays the set; its files remain release assets, and the copy in the docroot stays there (no deploy deletes it).

## The set

The page plays `media/trident.pink.set.mp3` (20 min) from the bottom bar;
the file is a [release asset](https://github.com/cyberia-to/trident/releases/tag/set-2026-09-17),
not tracked in git, and `deploy.nu` never deletes it from the server. If the
server copy is missing the player falls back to the release URL. Browsers
allow sound only after a gesture: the script tries at once, otherwise the
first click, key, touch or scroll starts it.

## Deploy

Today a deploy is by hand from a working tree of `master`: `nu scripts/deploy.nu`
(rsync to front-primary as the sites' user `cyber`). front-primary keeps no clone
and runs no cron for this site yet; the sync by itself from origin (`host/setup.sh`
installs a shallow clone and a per-minute `host/sync.sh` as `cyber`) is task 11 of apparatus `audit/front-primary-2026-12-07-incident.md` (the `cyber` crontab), under task 7 of the same audit and
apparatus `projects/deploy.md` and is not installed.

## Server

- nginx: `/etc/nginx/sites-enabled/trident.pink` (from `scripts/nginx-trident.pink.conf`)
- TLS: certbot
- analytics: lytics tracker, `/lytics/` proxied to 127.0.0.1:8091 on front-primary

## DNS

Served by cyberia's own nameservers (apparatus `dns/zones/trident.pink.zone`): `@` → front-primary 213.58.173.242.
