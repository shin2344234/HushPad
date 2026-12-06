# Manual checks

## Scripted first

`tools\checks.ps1` runs every check below that needs neither real Windows Hello nor a sign-in, on the debug sample (`target\debug\hushpad.exe --sample`, a throwaway vault in `%TEMP%\Hushpad-sample`). Build with `cargo build`, close any other debug Hushpad, then run it and leave the keyboard alone, since it sends keys and puts text on the clipboard:

```powershell
powershell -ExecutionPolicy Bypass -File tools\checks.ps1
```

`-Only capture,winlock,clipboard,tasks,library,panel,locktimer,passwords,recovery,wrap,shortcut,tooltips,export` picks checks, and `-Long` adds the 5 minute lock spot check. Every run appends a dated section of PASS, FAIL and SKIP lines to `docs\check-results.md`, headed by the commit it ran against. A full run takes about 10 minutes.

Each section below says which of its steps the script covers. The sample vault has no Windows Hello, so the script drives Windows messages and the sample's own screens, and whatever needs real Hello, a sign-in, another app or the installer stays on a human list. The Hello and sign-in part is the next section.

What is left needs a person at the keyboard. Run it on the release build after `cargo build --release`, and start it from a normal terminal or Explorer. The checks that put a vault at risk use a debug build, which keeps its own vault in `%APPDATA%\Hushpad.Debug` and its own Windows Hello key, so your real notes stay out of it.

## Human list: Hello and sign-in

Run this once on the release build of the commit you mean to tag (D-011). It is six steps and takes about 15 minutes. Nothing here can be scripted, because the sample vault has no Windows Hello and a script can't sign out of your session.

Build with `cargo build --release`, then start `target\release\hushpad.exe` from a normal terminal or Explorer. The release build opens your real vault in `%APPDATA%\Hushpad`, so don't enter wrong recovery keys on it. The steps only lock and unlock, and the one note password in step 5 is removed again at the end.

1. `human.hello-unlock`. Lock with Ctrl+L and choose Unlock with Windows Hello. The prompt should open on the same monitor as Hushpad and in front of it, and the notes should open. If you have a second monitor, move Hushpad there and repeat.
2. `human.hello-cancel`. Lock, start the unlock and cancel the Hello prompt. Hushpad should stay on the locked screen, show Windows' reason in red and still offer both buttons. Unlock with Windows Hello afterward and check it works.
3. `human.win-l`. With the lock timer on anything but Never, press Win+L, sign back in and show Hushpad. It should be locked. Then set the timer to Never. The row "Lock when Windows locks or sleeps" shows only then. Turn it off, press Win+L again and sign in. Hushpad should still be unlocked. Turn the setting back on.
4. `human.sleep`. With the timer on Never and "Lock when Windows locks or sleeps" on, put the PC to sleep from the Start menu and wake it. Hushpad should be locked. Unlock with Windows Hello.
5. `human.password-hello`. Set a password on a throwaway tab, lock with Ctrl+L and unlock with Windows Hello. That tab should show a padlock and stay locked. Remove its password from the tab menu when you are done. A vault made before note passwords existed refuses the password until you lock it and unlock it once with the recovery key.
6. `human.signin`. Turn on starting at sign-in, sign out and sign back in. Hushpad should be in the tray, hidden and locked. Show it and unlock with Windows Hello. Turn the setting off again if you don't want it.

The Installer section needs Hello too, in its steps 2 and 4. Run that section on the release installer in the same sitting and record each step it has as `human.installer-1` to `human.installer-5`.

Record every step in `docs\check-results.md`, in the line format the script uses. Append one section by hand, headed with the time, the short commit the exe was built from and `release build, by hand`, and write FAIL with what went wrong when a step fails:

```
## Run 2026-12-10 14:05, abc1234, release build, by hand
- 2026-12-10 14:06:12 | PASS | human.hello-unlock | the prompt opened on monitor 2, in front of Hushpad
- 2026-12-10 14:09:40 | FAIL | human.sleep | Hushpad was still unlocked after waking
```

v1 is tagged only when the latest by-hand section for the tagged commit holds a PASS line for each id above, and the latest scripted section for that commit has no FAIL.

## Screen capture

Scripted as `capture`: the window's capture flag and a screen grab with hiding off, on, and off again. By hand: steps 2 to 4, which need Teams, Discord and the snipping tool.

1. With hiding on in settings, show Hushpad over a window with something recognizable in it.
2. Share the whole screen in Teams and watch from a phone or a second account. The viewer should see the window behind Hushpad, or a black box, and never note text.
3. Repeat with a Discord screen share.
4. Press Win+Shift+S and take a full-screen snip. Hushpad shouldn't appear in it.
5. Turn hiding off in settings and snip again. Hushpad should appear now. Turn it back on.

## Lock timer

Scripted as `locktimer`: steps 1, 2, 3 and 5, and step 4 with `-Long`.

The timer counts from your last key press or click in Hushpad. Using other apps doesn't reset it.

1. Set the timer to 30 seconds, stop using Hushpad, and time it. The lock screen should come up between 30 and 31 seconds.
2. Repeat with 1 minute.
3. Set Never, wait two minutes, and check that nothing locked.
4. For the longer steps, spot-check 5 minutes. The rest share the same code.
5. Type in a note just before the timer runs out. Typing should restart the countdown.

## Windows lock and sleep

Scripted as `winlock`: steps 1 to 3, by posting the messages Windows sends for a lock and for sleep. By hand: a real Win+L and a real sleep once, and step 4, which needs real Windows Hello (human list steps 1 to 4).

With a lock timer set, Hushpad always locks on Win+L and on sleep. The row "Lock when Windows locks or sleeps" shows in settings only when the timer is Never.

1. With the timer on anything but Never, press Win+L, sign back in, and show Hushpad. It should be locked.
2. Set the timer to Never, turn "Lock when Windows locks or sleeps" off, and press Win+L again. Hushpad should still be unlocked after you sign in.
3. Turn the setting back on, put the PC to sleep from the Start menu and wake it. Hushpad should be locked.
4. Unlock with Windows Hello each time and check the prompt opens on the same monitor as Hushpad and in front of it.

## Task box and links

Scripted as `tasks` (HP-38), nothing left by hand. It types a link to a local listener and an open task at the top of the sample note, then checks that the hand cursor shows over the box, and over the link only with Ctrl held. A plain click checks and clears the box, with the autosave writing the note. Ctrl+click opens the link in the default browser, which leaves one browser tab open on a short page from the listener. A plain click on the link opens nothing and places the caret. The file and javascript schemes, and mailto, are covered by the test `ctrl_click_opens_http_https_and_mailto_links_and_a_plain_click_only_places_the_caret` in `src/editor/control.rs`.

## Move to library (F33, HP-47)

Scripted as `library`, nothing left by hand for the dialog. It opens the dialog from a tab's right-click menu and checks that the name starts empty and the top of the library is selected, that OK with no name is refused, that New shelf adds a row and opens its label so a typed name sticks, and that OK closes the tab and leaves the note's file in `notes\`. It reads the tree rows out of the app through process memory, since the classic tree view gives UI Automation no items. A second move finds the shelf used last selected, refuses a name used there in other case with the dialog still open, and Cancel leaves the tab. Moving the last tab leaves one new empty note. The library panel (HP-49) is the way to see the moved notes, so reopening one is checked there.

## Close confirm (F5, F29, HP-48)

Scripted as `close`, nothing left by hand. Ctrl+W on a new empty note closes it with no question. On a note with text it asks Yes (Move to library, the default), No (delete) or Cancel. The x button asks the same question. Cancel keeps the tab, Yes opens the Move to library dialog, and No deletes the note and its file.

## Clipboard

Scripted as `clipboard`: steps 1, 3 and 4 on the clipboard itself. Step 2 is checked through the formats that keep a copy out of Win+V history and the cloud clipboard, so look at Win+V once by hand.

1. Copy a line from a note and paste it into Notepad. It should paste normally.
2. Press Win+V. The copied line shouldn't be in clipboard history.
3. Wait 30 seconds and paste again. Nothing should paste.
4. Copy something in another app within those 30 seconds. Hushpad shouldn't clear it.

## Note passwords

Scripted as `passwords`: steps 1, 3, 4 and 5 on the sample, whose second note has the password `sample` and whose recovery key is the all-zero phrase. Step 2 needs real Windows Hello to unlock the vault, so it stays by hand (human list step 5).

1. Right-click a tab, pick Set password, and give it one.
2. Lock with Ctrl+L and unlock with Windows Hello. That tab should show a padlock and stay locked.
3. Open it with the password, then lock it again from the tab menu.
4. Open it with the recovery key instead of the password.
5. Remove the password from the tab menu, lock, and unlock. The note should open with the rest.

## Export

Scripted as `export`: both steps, with the image check done by reading the exported files.

1. Right-click a tab with an image in it and pick Export. The dialog should warn that the file isn't encrypted before anything is written.
2. Open the exported markdown in another editor and check the image shows from the folder beside it.

## Recovery key delay and erase

Scripted as `recovery`, for a vault without Windows Hello (D-031), on a copy of the sample vault started with `--vault` so a restart keeps the count. Two wrong keys set the count in `vault.json` to 1 and 2 with no wait, the count survives a restart, and the third wrong key erases the vault. It compares `%APPDATA%\Hushpad` before and after. The script never enters the right key, because on a vault without Hello that enrolls Hello again and raises a real prompt. The unit test `right_recovery_key_opens_without_hello` covers that reset.

The steps below are for a vault with Windows Hello (D-030), where the count is sealed and the waits apply. Nothing scripted covers them, and they raise real Hello prompts.

Use a debug build for these, since a wrong key here can erase the vault. Start with `target\debug\hushpad.exe` and set up a vault with a few notes you don't need. Keep the recovery key it shows.

Only a real recovery key from some other vault counts as a wrong try. A phrase with a typo fails its checksum and gets turned away before it counts. The 24-word phrase of 23 times "abandon" followed by "art" is a valid key that opens nothing, so use it as the wrong key.

1. In settings, set erase after 5 wrong keys.
2. Lock, choose the recovery key option, and enter the wrong key three times. The waits should run 1, 2 and 4 seconds.
3. Exit from the tray menu, start the debug build again, and enter a fourth wrong key. The wait should be 8 seconds, which shows the count survived the restart.
4. Enter the right key. The count should reset, and the next wrong key should wait 1 second again.
5. Keep entering the wrong key. The fifth one since the reset should erase the vault, and Hushpad should start over with setup.
6. Check that `%APPDATA%\Hushpad.Debug` holds no notes and `%APPDATA%\Hushpad` is untouched.

## Start at sign-in and shortcut

Scripted as `shortcut` and `tooltips`: the new shortcut hides the window and the hotkey message shows it, and hovering the gear and maximize buttons shows a tooltip. By hand: step 1 (sign out and in, human list step 6), the old shortcut no longer working, and the tooltip wording. The script never touches the sign-in setting or presses the old shortcut, because the debug build shares both with the installed copy.

1. Turn on starting at sign-in, sign out, and sign back in. Hushpad should be in the tray, hidden and locked.
2. Change the show-or-hide shortcut in settings and check the new one works with a single press and the old one doesn't.
3. Hover the gear and the maximize button. Each should show its tooltip.

## Installer

Not scripted. These steps need the installer's own pages and the installed copy.

A scripted silent install and uninstall already covers the files, the shortcut, the sign-in entry and the uninstall entry. These are the interactive parts.

1. Start Hushpad, then run the installer. It should ask you to exit Hushpad before it continues.
2. Exit Hushpad and finish the install with the sign-in box ticked. Hushpad should start from the last page and unlock your existing notes with Windows Hello.
3. Uninstall from Settings, under Apps, and answer No when it asks about your notes. `%APPDATA%\Hushpad` should still be there.
4. Install again. Hushpad should open the same notes with Windows Hello, without the recovery key.
5. On a throwaway account or after a backup, uninstall and answer Yes. `%APPDATA%\Hushpad` should be gone.

## New editor input (F31, HP-14)

Once the new editor is on screen (HP-32), check by hand what the scripted tests cannot see.

1. Switch to a Japanese or Chinese input method and type. No composition window should appear near the caret, and finished characters should land in the note.
2. Press Win+. and pick an emoji, then a kaomoji. Each should go into the note at the caret.
3. Type, stop for half a second and check the not-saved bar clears.

## File drop on the editor (F31, HP-70)

1. Drag a PNG from Explorer onto the middle of a note's text. The image should appear on its own line at the drop point.
2. Drag a PNG and a text file together. The PNG should go in, and a warning should say the other file was skipped, without freezing Explorer.
3. Drag two PNGs together. Both should go in, one after the other.

## High contrast in the editor (F32, HP-56)

1. Turn on a high-contrast theme (Alt+Left Shift+PrintScreen). The editor background, text, links, dim marks and table lines should switch to the theme colors at once, in the visible note and in the other tabs.
2. Select some text. The selection should be the solid highlight color, with the selected text in the highlight text color.
3. Switch to a different high-contrast theme, then turn high contrast off. The editor should follow each change without a restart.

## Library panel (F33, HP-49)

Scripted as `panel`, nothing left by hand. Ctrl+O and the open-book button (just left of the gear) each open and close the panel, and the editor loses and regains the panel's width. An empty library shows the message about the tab's right-click menu. After two notes are put away, the tree shows the shelf with both notes by name. Resting the pointer on a note shows a tooltip with the date it was put away, read through UI Automation. Opening a note from the panel is HP-50, and clearing the panel at lock is HP-54.

## Library panel look in high contrast (F33, HP-79)

1. Open the panel (Ctrl+O) with a shelf and two notes in the library, then turn on a high-contrast theme (Alt+Left Shift+PrintScreen).
2. The panel's background, names, chevrons and scroll bar should take the theme's colors, with no dark-palette part left. The selected row and the row under the pointer should show the theme's face color, like the tab strip.
3. Right-click a row. The menu should look like any other system menu in the theme.
4. Turn high contrast off. The panel should return to the dark palette and its dark menu.

## Vault header seal and recovery counter (SR-1, HP-80)

These need a real Windows Hello prompt, so the unit tests only cover the vault side. Use a copy of the debug vault, never the real one.

1. With a vault that has Hello set up, edit `vault.json` in a text editor (change `lock_after`, or the escrow `public` value) and start Hushpad. The Hello unlock and the recovery key should both refuse, and the message should say vault.json was changed outside Hushpad.
2. Type a valid but wrong recovery key. Windows Hello should ask first, then the screen should ask you to wait 1 second. Restart Hushpad and try again at once. The wait should still apply. Edit `failures` in `vault.json` to zero. The wait should still apply.
3. Cancel the Hello prompt on the recovery screen. The screen should say recovery needs Hello and count nothing.
4. Open Windows Settings and remove the PIN (or delete the Hello key) so Hello isn't available. A wrong recovery key should say two more will erase the vault, then one more, then erase it and show setup. The right recovery key before that should unlock and set Hello up again.
5. Copy a vault from the 1.0.0 candidate build into the debug folder. Unlock with Hello. It should open with all notes, and `vault.json` should now hold `auth` and `counter` fields.

## Dependency advisories (SR-6, HP-85)

Before each release, check Cargo.lock against the RustSec advisory database. `cargo audit` does the check but is not installed on the build machine, and installing it needs Seth's OK. Without it, search https://rustsec.org/advisories/ for each crate in Cargo.lock that handles keys, ciphertext or tags (the RustCrypto crates, ctutils, universal-hash, hybrid-array) and note any hit against the locked version. Fix a hit with `cargo update -p <crate> --precise <fixed version>`, so no other crate moves, then run `cargo test`. ctutils is at 0.4.4, past RUSTSEC-2026-0385.

## Dialogs hidden from screen capture (SR-5, HP-84)

Needs a screen share or a screenshot tool that honours the capture exclusion (Snipping Tool, Teams, OBS window capture). Use the debug build.

1. Leave "hide from screenshots" on, start a screen share, and open Hushpad with a note and a shelf in the library.
2. Choose Move to library on a tab. The dialog should show as a blank or missing window for the viewer, while you still see it. Do the same for the message boxes: delete a note, remove a note password, and export a note.
3. Turn "hide from screenshots" off in settings. The Move to library dialog and the message boxes should now appear in the share.

## Whole-folder rollback warning (HP-87)

Use the debug build. It keeps its own registry value under `HKCU\Software\Hushpad.Debug`, apart from the installed copy.

1. Run `hushpad.exe --sample` or use the debug vault, unlock, edit a note and lock. Copy the whole vault folder (`%APPDATA%\Hushpad.Debug`) to a backup folder.
2. Unlock again, type something, lock. Quit.
3. Close the app, then copy the backup folder's `vault.json`, `index.nm`, `notes` and `images` back over the vault folder.
4. Unlock. A warning should say the vault folder is older than the last one opened on this PC, and the notes should open. Lock and unlock again: no warning.
5. Delete the `Index-...` values under `HKCU\Software\Hushpad.Debug`, restore the backup again, and unlock. No warning should show, as on a new PC.
