# App Store Connect Copy

Text to paste into App Store Connect fields, kept here so what is live is in the repo. Same sections as zwipe's `form_fields.md`. Update a field here the day it changes in the console.

Release-note rule: keep every "What's New" within 500 characters. Cairn is iOS only today, but the same text would go to Play unchanged if an Android build ever ships, and the rule keeps the notes short regardless.

---

## Name (max 30 characters)

Cairn Counter

"Cairn" alone was taken when the app record was created on 2026-10-18. The home-screen name stays Cairn; that comes from the bundle's display name, not this field.

---

## Subtitle (max 30 characters)

A lifetime counter

---

## Promotional Text

(170 character limit. Can be changed without a new submission; refresh it between releases.)

Count the things you do, for life. One tap a day, and the total breaks down by year so it means something. Everything stays on your phone.

---

## Description

Cairn counts the things you do, for life. Name a counter, tap when you do the thing, and the total only goes up.

It was built for pull-ups and push-ups, but pages read or miles run work just as well. Anything you count in whole numbers does.

Set a goal and three rings fill for today, this month and this year. Cairn tells you if you're ahead or behind, and what today needs to be to catch up. Rest days don't count against you. Hit the goal and you get a little celebration.

Each counter keeps its whole history: a heatmap, trends, your best days, and every year side by side.

There are 45 color themes, a quote on the home screen, and a CSV export if you want your numbers somewhere else.

Everything stays on your phone. No account, no server, no ads.

---

## What's New in This Version

Lives in [`../../../store-submissions/`](../../../store-submissions/README.md), one directory per version. Paste from `store-submissions/<version>/whats_new.md`.

---

## Keywords (max 100 characters, commas included)

The field counts the separators, so a comma costs as much as a letter. This is 80. Do not pad it to the limit: a term added later has to fit.

counter,tally,pull-ups,push-ups,habit,streak,lifetime,tracker,goal,daily,workout

---

## Other Fields

| Field | Value |
|-------|-------|
| Support URL | https://scottyfermo.com/side-quests/cairn |
| Marketing URL | https://scottyfermo.com/side-quests/cairn |
| Privacy Policy URL | https://scottyfermo.com/projects/cairn/privacy (portfolio `src/pages/privacy.rs`; Apple requires one for every app, collecting or not) |
| Version | 1.5.1 (must match the build's `CFBundleShortVersionString`; the console creates the version as "1.0", change it) |
| Copyright | 2026 Scotty Fermo |
| Routing App Coverage File | (leave empty) |

---

## App Review

### Sign-In Information

No account. Leave sign-in off.

### Notes

A personal counter with no account and no network. Open the app, tap Add to make a counter, then + on it to log today's count. Config has the settings, each with a ? that explains it. Nothing in the app needs a connection.

---

## App Information

| Field | Value |
|-------|-------|
| Category | Health & Fitness |
| Secondary Category | Productivity |
| Age Rating | None for every question: 4+ |
| Content Rights | Yes, necessary rights held: the 72 one-line quotes, each attributed to its speaker and source |
| Pricing | Free |
| App Store Version Release | Automatically release |

---

## App Privacy

Data Not Collected. Nothing leaves the device; there is no account, no analytics and no network call.

---

## Screenshots

The current set is [`store-screenshots/2027-01-01/`](../../../store-screenshots/2027-01-01/README.md): five 1206x2622 PNGs in `app-store/` for App Store Connect's iPhone slot, from Cairn 1.9.0 on the iOS simulator in Gruvbox dark with demo data. Its README gives the order. The numbers are made up, so no real data is on the store. Redo the set when the screens change. From April 2027 Apple also wants iPhone Duo screenshots for apps on the iOS 27.1 SDK or later.
