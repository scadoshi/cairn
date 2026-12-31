# Changelog

Unreleased entries collect at the top. At cut time they move under a version heading with the date, and `Cargo.toml` bumps in the same commit. A version's date is the day its build is cut and submitted, never moved to the day it goes live; the portfolio's `RELEASES` entry uses the same date. See `development/versioning.md` for what bumps what.

Every entry added here also goes into portfolio's `src/changelog.rs` in the same sitting, in `UPCOMING` under the next version, reworded to zwipe's rules (one phrase, no period). At cut time the version moves there from `UPCOMING` to the top of `RELEASES`, with the date of its heading here written as `Some(Date::new(year, month, day))`. That file is what scottyfermo.com/projects/cairn/changelog shows, and the app has no other public changelog.

## Unreleased

- The week over New Year counts all its days in Trends, in both years.
- An entry dated tomorrow counts its day in the rings, Bests, the year's figures and the streak.
- Deleting a counter goes back to the screen you were on before it, and Back skips the deleted counter.
- Settings that can't be read are kept until you change one.
- A new day start is saved only once past taps have moved to match it.
- The 60 day chart's 7-day average covers a whole week at every point.
- Create counter always opens on Per day.
- Home keeps its quote through the hour that repeats when the clocks go back.
- A counter that can't be read says so with Retry, and the others stay on Home.
- On Android, pressing Back on Home leaves the app instead of crashing it, and it opens again where you were.
- By year keeps a counter's first year at its real daily average after New Year, counted from the day the counter was made.
- Typing fast in a counter's name or goal no longer loses letters while the phone is busy.
- A goal too large to keep says the most it can be.
- In Edit counter, tapping the word Name or Goal puts the cursor in its box, as in Create.
- The menu has a Home button, first in its row of icons, in place of the word Home at the top of the counters.
- Shorter headings, labels and hints across the app, and the minus dialog says in its title that it takes from today.
- A picked theme slides the marker to its row, then the new colors fade in, in place of a sweep across the screen.
- A second quick tap on Cancel, Close, Save or a counter's dots menu no longer presses what was behind the dialog, drawer or menu.
- Each field in the Create and Edit counter drawer has its own ?, in place of one in the drawer's header.
- A play button beside Goal animation in that drawer plays the pick, and play in Settings is now the size of the ? beside it.
- Progress bars, and the fill inside the goal rings, take square, squircle or round ends from the Ring shape setting, however short the bar.
- On Vantablack, drawers, dialogs and menus have a faint edge.
- A counter's Total, Per day, Active days and All days buttons sit under the trend chart, smaller than the chart picks.
- The Trends hint says Weeks and Months cover this year and what Active days and All days count, and the Ring shape hint names the counter's screen.
- Themes open from the palette in the menu, and Settings no longer has a Theme row.
- Neovim is with the black and gray themes.
- Drawers sit on the page color, with their title and x at the same edges as the menu's.
- Every button has the same gray and changes while held, and the menu's icons line up with its title.
- A counter's screen draws its figures as rings and bars in place of rows of numbers.
- A yellow tag on Home says how far behind pace the year is.
- Goal rings and their color marks are squircles, and Settings has a Ring shape option for circles or squares, with a preview that morphs between them.
- A new look built on the same kit as zwipe, with each counter on Home a full-width section of the screen and new buttons, chips, drawers and menu.
- Goals, dates and pace have their own colors in every theme, and the Every day grid uses the theme's accent.
- A counter opens from the arrow button beside its name.
- On Home, a counter's edit button sits beside its open button.
- Delete sits in the dots menu beside a counter's name.
- Settings has a Font option, JetBrains Mono or Iosevka Aile.
- Cairn opens straight to Home, with no splash screen.
- A new counter's pace counts from the day it was made, not January 1.
- Today's share of a goal is due today, so pace shows it as behind until you log it.
- A counter made partway through the year celebrates goal marks against its own target.
- The note from the developer and About open in the middle of the screen over the menu, which stays open behind them.
- A tap between two chips picks the nearer one.
- Seven new quotes from ultra runner Mark Dowdle.
- The This week chart shows Monday's count.
- Home counters with a goal show rings that fill for today, this month and this year, beside their figures, and move with every tap.
- Home's totals sit in one row, with goals met as a count over its total.
- A new counter's rings show from the start, and the first tap no longer pushes Home down.
- With no counters yet, Home centers a Create new counter button below the quote.
- Home's title is centered over a line, as on the other screens.
- A streak of one reads 1 day.
- The Pulse celebration's rings round like the phone's screen.
- Today, this month and this year read as a count over the ring's target.
- Home's top totals shorten big numbers from 1,000 up, so 1,125 reads 1.12k.
- A goal counter on Home sets its figures in two rows of two beside the rings, with full numbers, and month and lifetime line up from one counter to the next.
- A counter's screen shows exact counts, so 99,999 of 100,000 no longer reads 100k.
- A counter whose year goal is reached reads goal met, with nothing left to go today, and counts in Home's goals met.
- A +1 then a -1 leaves a toast saying the counter is back where it was, in place of +0.
- With a hint open, one tap on another ? opens that one, and Escape closes the hint alone.
- The best week says Week of its date, and the Hour chart writes its hours as Settings does, 8am and 8pm.
- Settings' second export row is named Spreadsheet, with an Export CSV button.
- Settings labels are a little larger.

## 1.5.1, 2026-12-02

- Sheets are one color from the title bar down, split only by the line under the title.
- When toasts stack or unstack, each eases to its new width, and older ones keep to one line.
- In the Material and Matte Black dark themes, card borders stand out more against the page.
- Dialogs have a stronger border.
- On a wide window, the Themes sheet has a stronger border.

## 1.5.0, 2026-11-21

- Stat tiles and the lifetime box have bigger numbers.
- Toasts rise from the bottom edge and drift up as they fade out.
- Stacked toasts line up behind the newest.
- Toasts stamp down as they land, coming in big and settling with a small bounce.
- A single toast no longer blocks taps on what sits under it.
- Closing one stacked toast with its × leaves the others where they were.
- Cards have squarer corners, and every tag and button shares one smaller corner that sits inside a card's.
- On a computer, hovering a day in the Every day grid names it.
- A tap on a counter's step buttons shows its name and change in one toast that counts up as you keep tapping.
- Toasts sit in the bottom-left corner the same distance from the left and bottom edges, over the dock when there is one.
- On a keyboard, t opens Themes.
- Jump keys, g g for the top of a screen or Shift+G for the bottom.
- On a phone, Themes opened from the menu fills the window instead of the menu's box.
- The open menu has a rule under its header.
- The open menu's bottom row no longer sits on its edge.

## 1.4.3, 2026-11-15

- In the menu, the row of icons under the counters is centered.
- In a counter's Every day grid, the weekday names stay at the left while the weeks scroll under them, and it opens on the newest weeks with no month name cut in half at the edge.
- On a touch screen, a tapped button no longer stays highlighted.
- A counter's stat tiles and lifetime box have corners that follow their card's, so the gap around them stays even.
- The last row of a sheet always scrolls clear of the save button.
- In Settings, each Change button is a pencil and the light and dark toggle is a sun or moon, so a long theme name no longer gets cut off.
- In Settings, a value that fits beside its row's name shows in full, such as Level up beside Goal animation, instead of ending in an ellipsis.
- Cards, the dock and sheets cast shadows in three clear levels, so what sits above what reads at a glance.
- Spacing follows one scale, so buttons, chips and headers line up.

## 1.4.2, 2026-11-13

- A new quote: Marcus Aurelius on the present weighing heavier than the future or the past (Meditations 8.36, Farquharson translation).
- Every sheet shows a handle where to drag it, with a grab cursor on a computer.
- In Themes, the arrow keys and h, j, k and l move through the themes, gg and Shift+G go to the first or last, and Enter picks one.
- Tab stays inside an open dialog instead of leaving for the page behind it.
- An open sheet takes focus as it opens, keeps Tab inside, closes on Esc and gives focus back to what opened it.

## 1.4.1, 2026-11-08

- Opening another counter from the menu shows its figures right away instead of the last counter's.
- On a counter's screen the menu lights only that counter, not Home as well.
- Past a counter's goal, its Goal card counts how far past (+494 past goal) and needed per day reads goal met, instead of negative figures.
- After Save marks a field in the counter form, its message goes as soon as the field is right, instead of waiting for the next Save.
- Two counters can no longer share a name, whatever the case: Create and Edit say the name is taken.
- Counters that already share a name are renamed once on update: the oldest keeps it and the later ones take (1), (2) and so on.
- Import renames a backup's repeated names the same way, matches names whatever the case, and its count of counters already here matches what it keeps.

## 1.4.0, 2026-11-08

- Home and a counter's screen move to the new day at the rollover hour, and pick up today's figures when you come back to the app, without a relaunch.
- A tap after the day turns counts on the new day, so a minus can no longer take away from yesterday's figure.
- Cairn opens on Android, keeping its counters in the app's own storage there.
- When iOS closes Cairn's page in the background to free memory, Cairn draws itself again when you come back instead of showing a frozen screen.
- Settings has a Backup row: Export saves every counter, its settings and every tap in one file, and Import brings that file back, asking before it replaces a counter you already have.
- Every theme, light and dark, draws its titles, labels, buttons and errors clearly enough to read.
- On a phone, small buttons answer a tap that lands just outside them.
- Toasts appear at the bottom left instead of over the header.
- A plain tap, a theme pick, the dark toggle and a Settings change no longer raise a toast: the screen already shows them.
- On Android the keyboard no longer covers a sheet's checkmark.
- A best's date or month stays on one line.
- Export says "1 file" when it writes one, and no longer leaves a log file beside your counters.
- Each Settings row keeps its name, value and buttons on one line on a phone.

## 1.3.0, 2026-11-05

- The header is the shared nav bar: the screen's title and its "?" in the middle, a hamburger on the right, and a back arrow on the left on every screen but Home. It slides away as you scroll down, its title and buttons fading into it, and back as you scroll up; once it is gone a rule sits under the status bar.
- The hamburger opens a menu that lists your counters, tap one to open it, with a footer of icons: Home, Settings, an "i" with the version and a link to this changelog, a palette for the theme and a sun or moon for Dark/Light, with the "!" at the left end.
- Config is now Settings.
- The "!" no longer links the changelog.
- Settings no longer shows the version.
- The bottom footers are gone. Create is a + floating at the bottom right of Home.
- On a counter's screen, Edit is a pencil floating at the bottom right and Delete sits in a Danger zone panel at the bottom.
- The step buttons sit inside their counter's card and panel, and the card's Edit is a pencil.
- Sheets close with an x in their title bar or a drag down, and save from a checkmark at their bottom right.
- Goal animation's Test is a play button beside the checkmark.
- The quote panel is titled Featured quote, with the countdown to the next quote beside the title and only the author and source under the quote.
- The counter form outlines the field an error belongs to and puts the message under it, instead of one line at the bottom.
- Light themes keep every chip and toast readable, and the page fills to the bottom edge.
- Hints show an icon button as the icon itself, in the button's own squircle, instead of naming it in words.
- Home before any counter reads Create a counter with the button that starts one.
- Settings' Theme row puts the palette on its Change button, as the Dark button carries the moon.
- The Themes sheet saves a theme as you tap it and stays open, with no checkmark.
- The menu keeps a little room under its last counter above the footer.
- The menu's counters scroll with no scrollbar showing.
- The Themes sheet groups its themes under chips.
- The menu and the sheets drop the grid of squares behind their contents.

## 1.2.0, 2026-11-01

- Links open inside Cairn instead of switching to Safari.

## 1.1.4, 2026-10-29

- The "!" in the header links to this changelog.

## 1.1.3, 2026-10-28

- Settings names the theme's mode Dark or Light, capitalized.

## 1.1.2, 2026-10-28

- The changelog page's version chips list each minor version with its patches, not every patch.
- A new quote that arrives while the app stays open types out in full, with its author, source and countdown, instead of keeping the old words.
- The heatmap's total and logged days sit under it as tags. On the phone, a tapped day's count and date replace them for a few seconds instead of floating over the grid.
- A counter's lifetime number sits in a box, matching the tiles under it.
- A counter made today reads lifetime, without a since date.

## 1.1.1, 2026-10-21

- Flexoki replaces Visual Studio, which now opens as VS Code.
- Synthwave '84's colors match the original theme.

## 1.1.0, 2026-10-21

- Four Monokai Pro themes: Pro, Machine, Octagon and Spectrum, each in dark and light.
- Editor defaults as themes: Darcula, Xcode, Visual Studio, Eclipse and Neovim, each in dark and light.
- Ten more themes: Bluloco, GitHub High Contrast, Kanagawa Dragon, Material, Melange, Modus, Nightfox, Oxocarbon, Poimandres and Terafox, each in dark and light, bringing the set to 50.
- The theme and App icon pickers group themes under headings by look, with high contrast and color blind last.
- Ristretto is now called Monokai Pro Ristretto.
- The App icon picker offers the new themes too.
- The backdrop is a field of shaded squares instead of grid lines, on screens and sheets.
- The app opens on a short splash: the backdrop rains in and the C resolves over it before the first screen, whose cards, figures and quote arrive as it leaves.
- The app icon can match your theme, switching with it in dark and light.
- The app no longer flashes unstyled for a moment before the splash.
- The logo builds left to right, its shape arriving as noise and then decoding into the mark, on the splash and the home screen.
- The splash's logo leaves the way it arrived, turning back to noise and clearing left to right before the home screen shows.
- The splash spells out the full Cairn wordmark.

## 1.0.0, 2026-10-20

The first App Store build; everything before this shipped straight to the phone.

- Config has an About section with the app version, the same row Zwipe's Profile shows.

- Cards sit 1rem apart on every screen, matching Zwipe.

- Labels, titles, counts and chart lines each have their own color in every theme, and titles, selections and labels use the colors each theme's own editor scheme gives them.

- Goal animations stack. Firing one while another is playing layers it on top instead of cutting the first short, up to eight at once.

- The Goal animation sheet has a Test button that plays the picked animation, over the sheet, before you save it.

- Typewriter and Stamp are gone from the goal animations. A counter that had one plays the default.

- Line charts stay at zero on rest days next to a big day, instead of dipping below the axis.

- The heatmap stops at its newest week instead of rubber-banding past it, and a glowing day on the edge shows its whole glow.

- Picking a theme after flipping Dark mode in Config keeps the dark mode you set. It used to switch it back.

- The quote's author, source and countdown are tags in one wrapping row, which arrives with its divider once the quote finishes typing.

- New quotes from Yoda and Apollo Creed.

- A "!" in the header's left corner opens About the developer, with a link to scottyfermo.com.

- Tapping the mark on Home plays its decode again.

- On app open, the quote of the hour types itself out behind a block cursor, one steady letter at a time.

- iOS: buttons respond while a screen is still scrolling, rather than once the scroll comes to rest.

- iOS: swiping back from the left edge works while a screen is still scrolling.

- Every figure rolls its digits into place as its card comes into view, and
  again when a tap changes it: the odometer, every tile, the goal chips, the
  year table, the chart's average and spread. The mark and the charts hold
  their entrance the same way, so a card below the fold arrives as you reach
  it rather than unseen at load. The system's Reduce Motion setting turns all
  of it off.

- A counter's screen has a new card, Every day: the last year as a grid, a
  column per week, each day shaded by how it ranks against the counter's
  other logged days, the biggest days lit. Tap a day for its count. It
  scrolls sideways and opens on the newest weeks.

- The home mark resolves from static as the screen opens, and again when the
  Mark setting switches between the C and the S.


- Celebrations now fire on three things, not one: a counter finishing its
  day, the tap that finishes the last counter of the day, and passing
  another tenth of the year's goal. Same animation for all three, different
  words: the day's own lines, a set for the whole day being cleared, and the
  figure itself for a tenth ("40% of the year"). Rarest wins when a tap
  crosses more than one.

- Something happens when a counter's daily goal is met. Six of them: a level
  up, with the words, a beam of light and sparks rising with it; falling
  confetti; party poppers from the bottom corners; the success line typed out
  behind a block cursor; the line stamped on; or rings pulsing inward from the
  screen edge. Random rotates through them.
  It fires from the tap that crosses, so reopening the app on a finished day
  celebrates nothing. Set app-wide under Goal animation, and per counter in
  its Edit sheet, where Default follows the app-wide choice. Schema v7.
- Toasts moved to the top left and stack downwards, fading in and out. They
  used to sit above the bottom bar, over the buttons of the last counter in
  the list.
- Step now offers 20, 30 and 40 alongside the sizes it had.
- An optional big step per counter, giving a bar of `-20 -10 +10 +20 Edit`.
  Schema v6; counters without one keep three buttons.

- Renamed to Cairn. The bundle id `com.scadoshi.count` and the data folder
  `scadoshi-count/count.db` deliberately did not move: both are permanent once
  real data exists.
- One screen instead of two. Home and the counter list merged, with the mark
  and the date sharing the hero's top row.
- Cross-counter figures: logged today, goals met, lifetime across everything,
  and a streak counting days anything at all was logged.
- A goal tag on each card counting down to the day's share, green once met.
- Goals per week, alongside per day and per year.
- A quote that turns over on the clock hour, 41 of them, each sourced.
- A "?" in every screen and sheet header, explaining what that screen does.
- A Mark setting, switching the home logo between the C and the owner's S.
- Tapping a counter's name or numbers opens it; the Open button is gone.
- Toasts report what a tap actually did, so an empty day reads "-0".
- Shipped to a real phone, with backup and restore tooling around it.

- Counters with per-day entries, a lifetime odometer, and per-year breakdown.
- Goals per day or per year, with pace: target today, ahead or behind, needed
  per day, projected year end.
- A step per counter, one of 1, 5, 10, 20, 25, 30, 40, 50, 100.
- Trend charts: this week, 60 days with a 7-day average, weekly totals,
  monthly averages, weekday pattern, hour of day.
- A numbers card: streaks, consistency, last 7 days against the 7 before,
  best week and month, days since last logged.
- Theme picker and dark mode, persisted. Toasts on every significant action.
- CSV export, one file per counter, day and count.
- OS back gesture on iOS and Android, closing open sheets first.
