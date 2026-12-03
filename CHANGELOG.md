# Changelog

## 1.2.2 – 2026-12-03

- **Lighter on the computer.** The clock rests between changes instead of redrawing twice a second: with seconds hidden, a still board is drawn once a minute, as the time moves on, and when a chime, a snooze, a refresh or a bulb is due. Moving cards, lamps and smoke are drawn at up to sixty frames a second, not as fast as the screen allows. Cards at rest go to the graphics card in one batch rather than one for every half of every card, and the sound does no work while it's silent. It no longer waits on the screen's refresh as well, which kept some graphics drivers busy on the processor for every frame, so seconds ticking over cost far less.
- **Drawing with DirectX** on Windows, now the standard there: DirectX is Windows's own, and much the lighter on it, with seconds ticking over at a fraction of the work. If DirectX can't run on the graphics card itself, the clock starts with OpenGL instead, and remembers. To choose, Settings, Window and About, **Drawing with** DirectX or OpenGL, from the next start (**Restart now** does it straight away). Thanks to Craig for measuring each try.
- The user guide covers Drawing with, and what to do if the clock looks wrong on Windows.

## 1.2.1 – 2026-11-02

- **The janitor has a hand brush** now, at Oscar's suggestion: a short wooden one with dark bristles, kept low along the foot of the board, instead of a broom. It sweeps back and forth: a push, a short draw back with the bristles lifted, and another push, the glass staying where each push left it.
- Test builds say so at the foot of Settings: "a test build", rather than the date of the release they follow.
- Fixed: on some Windows computers, hiding or showing the title bar left a black strip where it had been, and the right-click menu picked the item below the one under the pointer. The clock now opens without its title bar if it was hidden, instead of losing it a moment after opening, and when you hide or show it, nudges its size so Windows tells it how big it really is. Thanks to Craig for finding it, and for testing each fix. On a few older laptops it persists, down to their graphics drivers: the guide says what to do.
- The user guide covers the hand brush and its strokes, says what to do about the title bar on older laptops, and thanks Craig for the Windows testing.

## 1.2.0 – 2026-10-30

- **A new Settings window**, easier to read and to find your way around. Pages down the side: **Clock**, **Places** and **Alarms** for the basics, **Effects** for the show, and **Window and About**. A live preview of the board along the top shows each change as you make it, including the place or alarm you're changing. Every setting says what it does, with switches and buttons instead of tick boxes.
- **Moods** on the Effects page: **Classic**, **Terminal 1975**, **Last flight out** and **Quiet library** each set the lamps, sound, refresh, flip speed and cards in one go, to fine-tune from there.
- **Find places by city**: search for any of over 7,000 cities and towns, by name ("Manchester", "São Paulo"), by name and country ("Paris, France"), or by country ("New Zealand" lists its cities, biggest first), as well as by time zone. A place added from a city takes the city's name, and its sky card goes by the city's own sunrise and sunset. Thanks to my Dad, who found the clock needed a much better list of places.
- **Places**: drag a place by its handle to move it, into another region too, or drag a region's heading to move the whole group. The board refreshes from the first row that changed down: from where a place went, moving up, or from where it left, moving down; the rows above stay as they are. Click a place to change its name, region, colour or time.
- **Alarms**: each on one line with its time, days and colour; click one to change it, or its cross to remove it ("Remove this alarm?" first).
- **Bulbs blow properly**: a white-hot flash and a pop, a thin trail of smoke carried off by the draught, and the glass falling to the foot of the board in a brittle scatter, where it lies, glinting, until the bulb is replaced. Then **the janitor** comes along the foot of the board with a broom and sweeps the glass off the nearer end, a stroke at a time.
- Bulbs can **Fail about every hour**, and **Blow one now** sets one off straight away. **Bulb sounds** have a volume of their own, and play whether the clatter is on or not.
- **Dimmer** for the lamps, from 25% to 160%, with **Normal** to go back.
- **Split-Flap Clock for Mac**: each release now has a Mac app too, for Apple silicon and Intel Macs. Thanks to Craig and Nicholas for testing it. On a Mac, Start when I log in makes a login item, and Show on all desktops is the Dock's: Options, Assign To, All Desktops.
- Each release carries `beer-money.txt` too: the other Timster's Audio Works apps, and how to shout the developer a beer.
- The user guide covers it all: the new Settings window page by page (Gate 05), moods, finding and moving places, the alarm list, the dimmer, bulbs that blow and the janitor, bulb sounds, and the Mac. Oscar, Craig, Nicholas and my Dad are in the acknowledgements.

## 1.1.0 – 2026-10-29

- Each alarm can have its own **Colour**, in Settings next to its reason: its row on the board, and its SNOOZE and STOP cards, ring in that colour. **Reset** goes back to the board's.

- **Lighting**, in Settings: the board lit by a row of warm incandescent lamps along its top, each casting a soft pool of light that fades down the board, with the cards' shadows falling below them. **Soft**, **Warm** or **Evening** (dimmer and more amber, with deeper shadows), or **Off** for the usual flat board. **Bulbs**: once in a while, at random and days apart, a bulb flickers, and sometimes it dies, leaving its part of the board dark for a while until it's replaced, when it sputters back on. Every few days, about once a day, or never. Dead bulbs are **Replaced for you** after a minute or so, or **Replace by hand**: a dead bulb stays out, even when the clock is restarted, until you click it on the board (the pointer turns to a hand over it), or right-click and choose **Replace the dead bulb**.

- **Card brightness**, in Settings: lighter cards with brighter pins, so the split and the edges show up better against the board (on white cards, a darker split and pins). **Classic** goes back to the usual look.

- The user guide covers everything in 1.1: day and night (a new Gate 09), lighting and bulbs (a new Gate 10), alarm reasons, colours, lit days and dates, the SNOOZE and STOP cards, white cards, card brightness, light or dark menus, flip speed, the version line and beer money.

- **Flip speed**, in Settings: how fast the flaps fall, from a quarter as fast (a stately board) to four times as fast (a frantic one), with **Normal** to go back. It sets everything: each flap's fall, the spin through the alphabet, and the ripple at start-up and on refreshes.

- When an alarm rings, **SNOOZE** and **STOP** flap cards appear under it, to press. They light up under the pointer. (A click anywhere else on the board still snoozes, and Esc still stops.)
- An alarm's days stand out: the days it rings on are lit yellow. An alarm can be set **On a date** instead, to ring once on that day.
- Alarms only ring for times that come round while the clock is running: starting the clock just after an alarm's time, or setting or changing an alarm for a time just gone, no longer rings it straight away. After the computer has been asleep, an alarm missed by less than 10 minutes still rings.
- **Board**: black cards, or white cards with dark letters. **Menus**: the right-click menu and Settings like your system, light or dark.
- The version and its release date are at the foot of Settings, with **Beer money**, for anyone who'd like to buy the developer a beer.

- Alarms have a **Reason**, for what each is for: when one rings, the end of its row flips to the reason, such as DENTIST, and stays there.
- Fixed: a ringing alarm's row no longer keeps flipping between NOW and ALARM. It flips to NOW (or its reason) once and stops; DELAYED while it snoozes.

- **Day and night**: an optional card at the end of each place's row, and after the main time, showing the sky there as a picture: morning (the sun rising over the horizon), day (the sun), evening (the sun setting into the sea) or night (the moon and stars). Morning is the hour around sunrise, from half an hour before to half an hour after, and evening the hour around sunset; they come from that place's own sunrise and sunset, worked out from where its time zone's city is, so midnight sun and polar night are right too. A place whose time is set by hand goes by its clock instead (sunrise at six, sunset at six). Turn it on in Settings, Display, **Day and night**: **Places** and **Main time**.

## 1.0.0 – 2026-10-28

Version 1: the clock, complete.

- **Alarms**, in Settings: as many as you like, each with a time, a label for the board, the days it repeats (or once), and whose time it follows: yours, or any place on the board. When one goes off, the board clatters, a row flips in under the time saying NOW and ALARM by turns, and an airport chime plays every few seconds, at its own volume, whether the clatter is on or not. Click the board to snooze for 9 minutes (the row says DELAYED and when it will ring again); right-click or press Esc to stop it. **Test** rings an alarm straight away. If the clock wasn't running or the computer was asleep when an alarm was due, it still rings if that was less than 10 minutes ago, and an alarm nobody answers stops by itself after 30 minutes.
- Settings opens next to the clock, to its right or, if there's no room, its left, instead of wherever the system puts new windows (on a widescreen, often the far side).
- The user guide covers alarms, has light pages as well as dark (it follows your system's setting, with a switch to flip it), and comes as two PDFs too, one dark and one light. Each release carries all three.

## 0.5.0 – 2026-10-28

- **No limit on places**, and an **Add** button: search for a time zone, pick it from the list (or take the best match) and press Add or Enter. The window never grows past the screen; the board shrinks to fit.
- **Set a place's time by hand**: choose "Set by hand" and enter the time it is there; the clock keeps that offset from UTC (without summer time changes).
- **Colours**: the main time, the date and each place can have their own colour, picked in Settings; Reset goes back to the board's yellow or white. Next to every colour button is a box showing the colour as `#RRGGBB`: type or paste a colour into it as `#RRGGBB`, `#RGB`, or `R, G, B`, which is what the picker's copy button gives.
- **Regions**: give places a region and the board groups them under a heading per region; places with no region go under OTHER unless they come first. Move regions up and down the board in Settings.
- A user guide: `Split-Flap Clock User Guide.html`, also attached to each release.
- Thanks to Oscar, who asked for all of the above and tested it.

## 0.4.0 – 2026-10-27

- **Sound**: the clatter of the cards when the board starts up and when it refreshes, made as it plays. Every flap that falls clicks, bigger cards sound deeper, each card sounds from its place on the board, and the last flap of each card lands with a knock. Turn it on in Settings (or from the right-click menu) and set the volume there.
- The clock itself stays quiet: the time changing makes no sound unless you also tick **Also when the time changes**.
- If the sound output isn't ready, as when the clock starts at login, the clock keeps trying for it.

## 0.3.1 – 2026-10-27

- The clock starts up the same way a refresh looks: the cards set off a moment apart, each at its own speed, and settle in any order instead of sweeping across the board. Cards that appear later, such as for a newly added time zone, do the same.

## 0.3.0 – 2026-10-27

- **At random** refreshes: the board refreshes after a random wait, between two times you choose in Settings (10 to 60 minutes apart to start with).
- A refresh looks more like the real thing. Every card starts a moment apart and runs at its own speed, so the board scrambles and settles card by card instead of sweeping from top left to bottom right.

## 0.2.0 – 2026-10-27

- The board refreshes: every hour on the hour, each card spins once round its drum and lands back where it was, rippling across the board like a real departure board. Choose every 15 or 30 minutes, every hour or never in Settings, or pick **Refresh the board** from the right-click menu.
- **Start when I log in**, in Settings. On Windows it adds the clock to your startup programs; on Linux it adds an entry to `~/.config/autostart`. If you move the exe, the entry follows it the next time the clock runs.
- **Show on all desktops**, in Settings and the right-click menu, keeps the clock on every virtual desktop or workspace. On Windows the clock has no taskbar button while this is on.
- On Linux the clock now runs as an X11 window wherever X11 is available (XWayland included), so Keep on top and Show on all desktops work on Wayland desktops too.

## 0.1.0 – 2026-10-26

The first release.

- A split-flap display of the local time, with cards that fold over when they change and a small date line under it.
- Yellow or white digits on black; 12- or 24-hour time; seconds if you want them.
- Up to ten other time zones listed below, departure-board style, each with its own name, time and day.
- Keep on top, a frameless window option, and a Size control. Right-click the clock for the menu; drag it to move it.
- One file for Windows and one for Linux, with nothing to install.
