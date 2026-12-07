# Check results

One section per run of tools\checks.ps1. Each line is time, result, check id, what was seen.

## Run 2026-12-06 00:19, fa3cb17
- 2026-12-06 00:11:13 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 00:11:15 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 00:11:15 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 32% of sampled pixels differ from the grab with hiding off
- 2026-12-06 00:11:17 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 00:11:20 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 00:11:21 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 00:11:25 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 00:11:32 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 00:11:42 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 00:11:45 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 00:11:45 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 00:12:17 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 00:12:48 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 00:13:25 | PASS | locktimer.30s | locked 30.3 s after the last input, expected 30 to 31
- 2026-12-06 00:14:31 | PASS | locktimer.1min | locked 60.3 s after the last input, expected 60 to 61
- 2026-12-06 00:16:37 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 00:17:34 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.4 s after the key press (still unlocked: True)
- 2026-12-06 00:17:34 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 00:17:37 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 00:17:39 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 00:17:44 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 00:17:47 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 00:17:51 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 00:17:52 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 00:17:57 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 00:18:13 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 00:18:17 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 00:18:25 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 00:18:39 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 00:18:42 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 00:18:55 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 00:19:20 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 00:19:20 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 00:19:27 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 00:19:28 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 00:19:29 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 00:19:33 | PASS | tooltips.gear | hovering the gear button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 00:19:34 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 00:19:39 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 00:19:39 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 00:19:42 | PASS | export.file | the markdown file was written
- 2026-12-06 00:19:42 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 00:19:42 | PASS | export.image-png | the image file is a PNG
2026-12-06 07:07:20 | PASS | hello.unlock-prompt | HP-5 AC1 by hand with Seth at 45aae8c: Windows Hello asked on unlock, and its prompt opened on Hushpad's monitor in front of Hushpad
2026-12-06 07:07:20 | PASS | hello.cancel-stays-locked | HP-5 AC2 by hand with Seth at 45aae8c: after cancelling the prompt Hushpad stayed locked, showed the reason in red, and offered Unlock with Windows Hello and Use recovery key. Forcing a Hello failure was not separately reported
2026-12-06 07:07:20 | PASS | hello.cancel-no-backoff | HP-5 AC2 by code: Work::Hello(Err) in src/window/session.rs only sets hello_broken and shows the message. Only wrong_recovery_key updates Failures, so a cancel never counts toward F18

## Run 2026-12-06 07:21, 84927f1
- 2026-12-06 07:16:55 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 07:16:57 | FAIL | capture.on | hiding on sets display affinity 0x11 (read 0x0)
- 2026-12-06 07:16:57 | FAIL | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 0% of sampled pixels differ from the grab with hiding off
- 2026-12-06 07:16:59 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 07:17:02 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 07:17:03 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 07:17:07 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 07:17:15 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 07:17:15 | FAIL | winlock | script error: A debug Hushpad is already running (PID 67520). Close it first; this script only stops what it starts.
- 2026-12-06 07:17:19 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 07:17:19 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 07:17:50 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 07:18:22 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 07:19:06 | FAIL | locktimer.30s | locked -1 s after the last input, expected 30 to 31
- 2026-12-06 07:19:06 | FAIL | locktimer | script error: A debug Hushpad is already running (PID 29060). Close it first; this script only stops what it starts.
- 2026-12-06 07:19:09 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 07:19:11 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 07:19:16 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 07:19:19 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 07:19:23 | FAIL | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 07:19:24 | FAIL | passwords.remove-warns | Remove password asks first
- 2026-12-06 07:19:28 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 07:19:28 | FAIL | passwords | script error: A debug Hushpad is already running (PID 70872). Close it first; this script only stops what it starts.
- 2026-12-06 07:19:36 | FAIL | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 07:19:49 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 07:19:53 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 07:20:06 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 07:20:32 | FAIL | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 3, vault.json present: True)
- 2026-12-06 07:20:32 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 07:20:39 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 07:20:40 | FAIL | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 07:20:41 | FAIL | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 07:20:49 | FAIL | tooltips.gear | hovering the gear button shows a tooltip: ''
- 2026-12-06 07:20:54 | FAIL | tooltips.maximize | hovering the maximize button shows a tooltip: ''
- 2026-12-06 07:20:58 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 07:20:58 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 07:21:02 | PASS | export.file | the markdown file was written
- 2026-12-06 07:21:02 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 07:21:02 | PASS | export.image-png | the image file is a PNG

## Run 2026-12-06 08:02, d8d0169
- 2026-12-06 07:49:25 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 07:49:26 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 07:49:26 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 96% of sampled pixels differ from the grab with hiding off
- 2026-12-06 07:49:28 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 07:49:31 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 07:49:32 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 07:49:36 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 07:49:43 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 07:49:51 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 07:49:55 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 07:49:55 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 07:50:26 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 07:50:58 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 07:51:35 | PASS | locktimer.30s | locked 30.6 s after the last input, expected 30 to 31
- 2026-12-06 07:52:41 | PASS | locktimer.1min | locked 60.5 s after the last input, expected 60 to 61
- 2026-12-06 07:54:47 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 07:55:43 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.6 s after the key press (still unlocked: True)
- 2026-12-06 08:00:49 | PASS | locktimer.5min | locked 300.5 s after the last input, expected 300 to 301
- 2026-12-06 08:00:53 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 08:00:55 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 08:01:00 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 08:01:02 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 08:01:06 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 08:01:08 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 08:01:12 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 08:01:28 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 08:01:32 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 08:01:40 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 08:01:53 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 08:01:56 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 08:02:09 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 08:02:35 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 08:02:35 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 08:02:41 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 08:02:42 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 08:02:43 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 08:02:47 | PASS | tooltips.gear | hovering the gear button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 08:02:48 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 08:02:53 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 08:02:53 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 08:02:56 | PASS | export.file | the markdown file was written
- 2026-12-06 08:02:56 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 08:02:56 | PASS | export.image-png | the image file is a PNG

## Run 2026-12-06 08:21, eae565f
- 2026-12-06 08:21:32 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 08:21:35 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings

## Run 2026-12-06 09:32, acb22c3
- 2026-12-06 09:31:46 | FAIL | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 09:31:46 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 09:32:17 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 09:32:49 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 09:32:53 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 09:32:54 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 09:32:54 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 58% of sampled pixels differ from the grab with hiding off
- 2026-12-06 09:32:56 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)

## Run 2026-12-06 09:34, acb22c3
- 2026-12-06 09:33:18 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 09:33:18 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 09:33:49 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 09:34:21 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy

## Run 2026-12-06 09:44, ae87d96
- 2026-12-06 09:43:56 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 09:43:56 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 09:44:27 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 09:44:59 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 09:46:01 | PASS | clipboard.winv-history | read Win+V history through the WinRT Clipboard.GetHistoryItemsAsync call 3 s after a Hushpad copy: history on (EnableClipboardHistory=1), the newest item is a marker copied from PowerShell just before, and no item holds the copied note text (HP-37)
- 2026-12-06 09:46:09 | PASS | clipboard.paste-notepad | Ctrl+V in Notepad 8 s after the copy pasted the sample note's text, read off a screenshot of Notepad (HP-37)

## Run 2026-12-06 10:03, d94b063
- 2026-12-06 10:02:36 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:52301/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 10:02:45 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 10:02:52 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 10:02:52 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 10:02:55 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 10:03:11 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 10:03:20 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:52301/hp38)')

## Run 2026-12-06 10:16, 8193dba
- 2026-12-06 10:15:54 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:15:56 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:15:56 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:15:56 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:15:57 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:15:58 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:16:00 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:16:00 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:16:01 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:16:02 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:16:03 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:16:06 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:16:09 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:16:09 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)

## Run 2026-12-06 10:18, e5892e1
- 2026-12-06 10:18:42 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:18:44 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:18:45 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:18:46 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:18:47 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:18:47 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:18:48 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:18:49 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)

## Run 2026-12-06 10:23, 9a435ec
- 2026-12-06 10:23:36 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:23:36 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:23:37 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:23:37 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:23:38 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:23:46 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:23:46 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:23:59 | FAIL | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Hushpad', want 2026-12-06)

## Run 2026-12-06 10:26, 9a435ec
- 2026-12-06 10:26:37 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:26:37 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:26:38 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:26:38 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:26:39 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:26:47 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:26:47 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:26:59 | FAIL | panel.tooltip-date | a note's tooltip shows its put-away date (saw '', want 2026-12-06)

## Run 2026-12-06 10:27, 9a435ec
- 2026-12-06 10:27:11 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:27:11 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:27:11 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:27:12 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:27:12 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:27:20 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:27:20 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:27:26 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)

## Run 2026-12-06 10:27, 9a435ec
- 2026-12-06 10:27:34 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:27:35 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:27:35 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:27:36 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:27:36 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:27:37 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:27:39 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:27:39 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:27:40 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:27:41 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:27:42 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:27:46 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:27:49 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:27:49 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 10:27:52 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:27:54 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:27:55 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:27:56 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:27:56 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:27:57 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:27:57 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:27:59 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)

## Run 2026-12-06 10:30, 943d4b9
- 2026-12-06 10:30:50 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:30:51 | FAIL | open.arrows | Down, Down, Up move the selection (saw Secret, Secret, Plans)
- 2026-12-06 10:30:52 | FAIL | open.enter | Enter on Secret opens it as a second tab and the library keeps one note (tabs 2, rows Secret)
- 2026-12-06 10:30:53 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:30:53 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:30:59 | FAIL | open.offers-old | the dialog did not open

## Run 2026-12-06 10:31, 943d4b9
- 2026-12-06 10:31:22 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:31:23 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 10:31:24 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 0)
- 2026-12-06 10:31:25 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:31:25 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:31:26 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 10:32, 943d4b9
- 2026-12-06 10:32:51 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:32:51 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 10:32:52 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 10:32:53 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:32:53 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:32:57 | PASS | open.password-opens | its own password opens it
- 2026-12-06 10:32:59 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 10:34, 943d4b9
- 2026-12-06 10:33:33 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:33:34 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:33:34 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:33:35 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:33:35 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:33:36 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:33:38 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:33:38 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:33:40 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:33:40 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:33:41 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:33:45 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:33:48 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:33:48 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 10:33:51 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:33:53 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:33:54 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:33:55 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:33:55 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:33:56 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:33:57 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:33:58 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 10:34:02 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:34:02 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:34:03 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:34:03 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:34:04 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:34:12 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:34:12 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:34:17 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)

## Run 2026-12-06 10:35, 943d4b9
- 2026-12-06 10:34:21 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:34:23 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:34:23 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:34:23 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:34:24 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:34:25 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:34:27 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:34:27 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:34:28 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:34:29 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:34:30 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:34:33 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:34:36 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:34:36 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 10:34:39 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:34:42 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:34:43 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:34:44 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:34:44 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:34:45 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:34:45 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:34:46 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 10:34:51 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:34:51 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:34:52 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:34:52 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:34:53 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:35:00 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:35:00 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:35:06 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)

## Run 2026-12-06 10:40, 5988b47
- 2026-12-06 10:39:34 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 10:39:37 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 10:39:44 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 10:39:47 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:39:50 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:39:52 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:39:54 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 10:39:56 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 10:39:58 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 10:39:59 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 10:40:00 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 10:40:03 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 10:40:05 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 10:40:06 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 10:40:06 | PASS | manage.files | the note files left match the notes kept (files 2)

## Run 2026-12-06 10:41, 5988b47
- 2026-12-06 10:40:14 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:40:16 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:40:16 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:40:16 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:40:17 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:40:18 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:40:19 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:40:19 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:40:21 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:40:21 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:40:23 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:40:26 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:40:29 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:40:29 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 10:40:32 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:40:34 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:40:35 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:40:36 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:40:37 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:40:37 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:40:38 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:40:39 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 10:40:44 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:40:44 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:40:44 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:40:45 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:40:45 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:40:53 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:40:53 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:40:59 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 10:41:09 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:41:10 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 10:41:11 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 10:41:12 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:41:12 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:41:16 | PASS | open.password-opens | its own password opens it
- 2026-12-06 10:41:17 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 10:42, 5988b47
- 2026-12-06 10:41:21 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:41:23 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:41:23 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:41:23 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:41:24 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:41:25 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:41:27 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:41:27 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:41:28 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:41:29 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:41:30 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:41:33 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:41:37 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:41:37 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 10:41:40 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 10:41:42 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 10:41:43 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 10:41:44 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 10:41:44 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 10:41:45 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 10:41:45 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 10:41:47 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 10:41:51 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:41:51 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:41:52 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:41:52 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:41:53 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:42:01 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:42:01 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:42:06 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 10:42:17 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:42:17 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 10:42:18 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 10:42:19 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:42:19 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:42:23 | PASS | open.password-opens | its own password opens it
- 2026-12-06 10:42:25 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 10:45, 2af402b
- 2026-12-06 10:45:28 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:30 | FAIL | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:36 | FAIL | move.name-asks | the same name asks ('') and No leaves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:43 | FAIL | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:49 | FAIL | move.loop-drag | Work onto Deep is refused ('', rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:51 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:53 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:57 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:45:57 | PASS | move.files | no note file moved or lost (files 4)

## Run 2026-12-06 10:47, 2af402b
- 2026-12-06 10:47:03 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:05 | FAIL | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:11 | FAIL | move.name-asks | the same name asks ('') and No leaves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:17 | FAIL | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:23 | FAIL | move.loop-drag | Work onto Deep is refused ('', rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:26 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:28 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:31 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:47:31 | PASS | move.files | no note file moved or lost (files 4)

## Run 2026-12-06 10:50, 2af402b
- 2026-12-06 10:50:35 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:50:37 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:50:40 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:50:44 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:50:46 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:50:49 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:50:51 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:50:54 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:50:54 | PASS | move.files | no note file moved or lost (files 4)

## Run 2026-12-06 10:51, 2af402b
- 2026-12-06 10:51:25 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:51:27 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:51:29 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:51:34 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:51:36 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:51:39 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:51:41 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:51:45 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:51:45 | PASS | move.files | no note file moved or lost (files 4)

## Run 2026-12-06 10:55, 2af402b
- 2026-12-06 10:55:25 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 10:55:27 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:55:29 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 10:55:33 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:55:36 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 10:55:39 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 10:55:41 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 10:55:44 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 10:55:44 | PASS | move.files | no note file moved or lost (files 4)

## Run 2026-12-06 10:56, 2af402b
- 2026-12-06 10:56:01 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 10:56:03 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 10:56:10 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 10:56:13 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:56:16 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:56:18 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 10:56:20 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 10:56:22 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 10:56:24 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 10:56:25 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 10:56:26 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 10:56:29 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 10:56:31 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 10:56:32 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 10:56:32 | PASS | manage.files | the note files left match the notes kept (files 2)

## Run 2026-12-06 10:56, 2af402b
- 2026-12-06 10:56:36 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 10:56:38 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 10:56:38 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 10:56:38 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 10:56:39 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 10:56:40 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 10:56:41 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 10:56:41 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 10:56:43 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 10:56:43 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 10:56:45 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 10:56:48 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 10:56:51 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 10:56:51 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)

## Run 2026-12-06 10:57, 2af402b
- 2026-12-06 10:56:56 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 10:56:56 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 10:56:57 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 10:56:57 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 10:56:58 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 10:57:06 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 10:57:06 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 10:57:12 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)

## Run 2026-12-06 10:57, 2af402b
- 2026-12-06 10:57:23 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 10:57:23 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 10:57:24 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 10:57:25 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 10:57:25 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 10:57:29 | PASS | open.password-opens | its own password opens it
- 2026-12-06 10:57:31 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 11:07, d45d121
- 2026-12-06 11:07:45 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:07:46 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 11:07:47 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 11:07:47 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 11:07:48 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 11:07:49 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 11:07:49 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)

## Run 2026-12-06 11:10, 1baa70d
- 2026-12-06 11:10:03 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:10:06 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:10:06 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:10:07 | FAIL | locklib.search-typed | the search narrows the rows (rows Work,Kept)
- 2026-12-06 11:10:08 | PASS | locklib.locked | Ctrl+L locks with the panel open
- 2026-12-06 11:10:08 | FAIL | locklib.rows-gone | the panel holds no rows after the lock (rows Work,Kept)
- 2026-12-06 11:10:08 | PASS | locklib.search-gone | no edit box holds the search text after the lock (texts '|')

## Run 2026-12-06 11:11, 1baa70d
- 2026-12-06 11:11:40 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:11:40 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 11:11:41 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 11:11:42 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 11:11:43 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 11:11:43 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 11:11:44 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)

## Run 2026-12-06 11:14, 1baa70d
- 2026-12-06 11:14:41 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:14:44 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:14:44 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:14:44 | FAIL | locklib | script error: Argument types do not match

## Run 2026-12-06 11:15, 1baa70d
- 2026-12-06 11:15:04 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:15:07 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:15:07 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:15:07 | FAIL | locklib.search-typed | the search narrows the rows (rows Work,Kept)
- 2026-12-06 11:15:09 | PASS | locklib.locked | Ctrl+L locks with the panel open
- 2026-12-06 11:15:09 | FAIL | locklib.rows-gone | the panel is hidden and holds no rows after the lock (2 rows)
- 2026-12-06 11:15:09 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')

## Run 2026-12-06 11:19, 1baa70d
- 2026-12-06 11:19:35 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:19:38 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:19:38 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:19:39 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 11:19:40 | FAIL | locklib.rows-gone | the panel is hidden and holds no rows after the lock (1 rows)
- 2026-12-06 11:19:40 | FAIL | locklib.search-gone | the search box holds no text after the lock (text 'Kept')

## Run 2026-12-06 11:20, 1baa70d
- 2026-12-06 11:19:56 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:19:59 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:19:59 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:20:00 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 11:20:02 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 11:20:02 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')

## Run 2026-12-06 11:23, 1baa70d
- 2026-12-06 11:20:18 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:20:18 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 11:20:21 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:20:21 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:20:22 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 11:20:24 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 11:20:24 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 11:20:28 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 11:20:28 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 11:20:29 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 11:20:29 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 11:20:30 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 11:20:38 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 11:20:38 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 11:20:49 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 11:21:04 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:21:04 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 11:21:05 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 11:21:06 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 11:21:07 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 11:21:07 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 11:21:08 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:21:25 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 11:21:27 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 11:21:29 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 11:21:33 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 11:21:36 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 11:21:39 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 11:21:41 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 11:21:44 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 11:21:44 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 11:21:51 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 11:21:54 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 11:22:01 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 11:22:03 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:22:07 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:22:09 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:22:11 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 11:22:13 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 11:22:14 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 11:22:16 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 11:22:17 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 11:22:20 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 11:22:22 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 11:22:23 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 11:22:23 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 11:22:33 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 11:22:34 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 11:22:35 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 11:22:36 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 11:22:36 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 11:22:40 | PASS | open.password-opens | its own password opens it
- 2026-12-06 11:22:41 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 11:22:45 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 11:22:46 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 11:22:46 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 11:22:47 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 11:22:47 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 11:22:48 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 11:22:50 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 11:22:50 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 11:22:52 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 11:22:52 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 11:22:53 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 11:22:57 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 11:23:00 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 11:23:00 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)

## Run 2026-12-06 11:23, 1baa70d
- 2026-12-06 11:23:10 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:23:10 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 11:23:13 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:23:13 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:23:14 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 11:23:16 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 11:23:16 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')

## Run 2026-12-06 11:26, 75a64a7
- 2026-12-06 11:26:01 | INFO | findpaint.explore | find edit 16449698

## Run 2026-12-06 11:26, 75a64a7
- 2026-12-06 11:26:38 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 11:26:39 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 11:26:40 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 11:26:42 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)

## Run 2026-12-06 11:26, 75a64a7
- 2026-12-06 11:26:53 | FAIL | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 11:26:54 | FAIL | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 11:26:55 | FAIL | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 11:26:57 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.34%)

## Run 2026-12-06 11:31, a2d9f91
- 2026-12-06 11:31:12 | FAIL | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 221F1E)
- 2026-12-06 11:31:12 | FAIL | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22, want 312D2B)
- 2026-12-06 11:31:12 | FAIL | panellook.hover | the hovered row uses the tab strip's hover fill (want 252728)
- 2026-12-06 11:31:12 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:31:13 | FAIL | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:31:13 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png

## Run 2026-12-06 11:31, a2d9f91
- 2026-12-06 11:31:36 | FAIL | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:31:36 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:31:36 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:31:36 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:31:37 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:31:37 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png
- 2026-12-06 11:31:49 | FAIL | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:31:49 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:31:49 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:31:50 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:31:50 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png

## Run 2026-12-06 11:32, a2d9f91
- 2026-12-06 11:32:08 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:32:08 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:32:08 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:32:08 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:32:09 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:32:09 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png
- 2026-12-06 11:32:21 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:32:21 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:32:21 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:32:22 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:32:22 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png

## Run 2026-12-06 11:32, a2d9f91
- 2026-12-06 11:32:44 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:32:44 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:32:44 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:32:44 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:32:45 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:32:45 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png
- 2026-12-06 11:32:57 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:32:57 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:32:57 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:32:58 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:32:58 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png

## Run 2026-12-06 11:33, a2d9f91
- 2026-12-06 11:33:22 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:33:22 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:33:22 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:33:22 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:33:23 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:33:25 | PASS | panellook.menu | the right-click menu is dark (pixel 30,31,34)
- 2026-12-06 11:33:25 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 11:33:37 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:33:37 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:33:37 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:33:38 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:33:39 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 255,255,255)
- 2026-12-06 11:33:39 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 11:34, a2d9f91
- 2026-12-06 11:34:00 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:34:00 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:34:00 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:34:00 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:34:01 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:34:02 | PASS | panellook.menu | the right-click menu is dark (pixel 30,31,34)
- 2026-12-06 11:34:02 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png

## Run 2026-12-06 11:34, a2d9f91
- 2026-12-06 11:34:21 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:34:21 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:34:21 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:34:21 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:34:22 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:34:23 | PASS | panellook.menu | the right-click menu is dark (pixel 30,31,34)
- 2026-12-06 11:34:23 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png

## Run 2026-12-06 11:35, a2d9f91
- 2026-12-06 11:34:53 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:34:53 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:34:53 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:34:53 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:34:54 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:34:56 | PASS | panellook.menu | the right-click menu is dark (pixel 30,31,34)
- 2026-12-06 11:34:56 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 11:35:08 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:35:08 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:35:08 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:35:09 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:35:10 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 255,255,255)
- 2026-12-06 11:35:10 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 11:35, a2d9f91
- 2026-12-06 11:35:29 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 11:35:29 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 11:35:29 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 11:35:29 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 11:35:30 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 11:35:31 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 11:35:31 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 11:35:43 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 11:35:43 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 11:35:43 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 11:35:45 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 11:35:46 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 11:35:46 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 11:38, a2d9f91
- 2026-12-06 11:35:55 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 11:35:55 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 11:35:56 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 11:35:57 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 11:35:57 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 11:36:05 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 11:36:05 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 11:36:16 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 11:36:27 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 11:36:27 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 11:36:28 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 11:36:29 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 11:36:29 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 11:36:33 | PASS | open.password-opens | its own password opens it
- 2026-12-06 11:36:35 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 11:36:42 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 11:36:45 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 11:36:52 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 11:36:54 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:36:58 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:37:00 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 11:37:02 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 11:37:04 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 11:37:05 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 11:37:07 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 11:37:08 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 11:37:11 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 11:37:13 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 11:37:14 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 11:37:14 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 11:37:31 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 11:37:33 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 11:37:35 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 11:37:39 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 11:37:42 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 11:37:45 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 11:37:47 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 11:37:50 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 11:37:50 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 11:38:05 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:38:06 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 11:38:06 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 11:38:07 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 11:38:08 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 11:38:09 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 11:38:09 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 11:38:19 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 11:38:19 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 11:38:22 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 11:38:22 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 11:38:22 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 11:38:24 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 11:38:24 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 11:38:28 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 11:38:29 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 11:38:29 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 11:38:29 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 11:38:30 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 11:38:31 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 11:38:33 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 11:38:33 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 11:38:34 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 11:38:35 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 11:38:36 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 11:38:39 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 11:38:43 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 11:38:43 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)

## HP-79 side-by-side comparison (2026-12-06)
Screenshots of the notes screen with the panel open were taken by `tools/checks.ps1 -Only panellook,panellookhc` (files hp79-panellook.png and hp79-panellookhc.png in %TEMP%) and compared by eye and by pixel probes. Dark palette: the panel's background matches the notes screen (1E1F22), the first row shows the tab strip's selected fill (2B2D31), the row under the pointer shows its hover fill (25272B), and names use the tab strip's font. The search box, the scroll bar and the right-click menu are dark. High contrast was simulated with the debug-only NM_FORCE_HC switch, which turns on the system-color path without changing the desktop theme: the panel then uses COLOR_WINDOW, COLOR_BTNFACE and COLOR_WINDOWTEXT like the tab strip and the editor, and the menu keeps the system look. A real high-contrast theme still needs the manual check in docs/manual-checks.md.

## Run 2026-12-06 11:47, 725164e
- 2026-12-06 11:44:27 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 11:44:27 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 11:44:58 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 11:45:31 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 11:45:34 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 11:45:37 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 11:45:45 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:65264/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 11:45:54 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 11:46:01 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 11:46:01 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 11:46:04 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 11:46:20 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 11:46:29 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:65264/hp38)')
- 2026-12-06 11:46:34 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 11:46:35 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 11:46:36 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 11:46:38 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)
- 2026-12-06 11:46:43 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 11:46:43 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 11:46:43 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 11:46:44 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 11:46:44 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 11:46:52 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 11:46:52 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 11:47:04 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 11:47:14 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 11:47:14 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 11:47:15 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 11:47:16 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 11:47:16 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 11:47:20 | PASS | open.password-opens | its own password opens it
- 2026-12-06 11:47:22 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 12:03, e4148eb
- 2026-12-06 11:51:05 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 11:51:06 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 11:51:06 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 52% of sampled pixels differ from the grab with hiding off
- 2026-12-06 11:51:08 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 11:51:11 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 11:51:12 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 11:51:16 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 11:51:23 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 11:51:32 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 11:51:36 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 11:51:36 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 11:52:07 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 11:52:39 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 11:52:47 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:59985/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 11:52:56 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 11:53:03 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 11:53:03 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 11:53:06 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 11:53:22 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 11:53:31 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:59985/hp38)')
- 2026-12-06 11:54:07 | PASS | locktimer.30s | locked 30.4 s after the last input, expected 30 to 31
- 2026-12-06 11:55:13 | PASS | locktimer.1min | locked 60.4 s after the last input, expected 60 to 61
- 2026-12-06 11:57:20 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 11:58:16 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.4 s after the key press (still unlocked: True)
- 2026-12-06 11:58:16 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 11:58:19 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 11:58:21 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 11:58:26 | FAIL | passwords.opens | the right password opens the note
- 2026-12-06 11:58:28 | FAIL | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 11:58:28 | FAIL | passwords | script error: Cannot convert argument "h", with value: "", for "SetText" to type "System.IntPtr": "Cannot convert null to type "System.IntPtr"."
- 2026-12-06 11:58:36 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 11:58:49 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 11:58:53 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 11:59:06 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 11:59:31 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 11:59:31 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 11:59:35 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 11:59:38 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 11:59:45 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 11:59:46 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 11:59:47 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 11:59:51 | PASS | tooltips.gear | hovering the gear button shows a tooltip: 'Settings (Ctrl+,)'
- 2026-12-06 11:59:52 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: 'Maximize (F11)'
- 2026-12-06 11:59:57 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 11:59:57 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 12:00:00 | PASS | export.file | the markdown file was written
- 2026-12-06 12:00:00 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 12:00:00 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 12:00:03 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 12:00:04 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 12:00:04 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 12:00:05 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 12:00:06 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 12:00:06 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 12:00:08 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 12:00:08 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 12:00:10 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 12:00:10 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 12:00:11 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 12:00:15 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 12:00:18 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 12:00:18 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 12:00:22 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 12:00:24 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 12:00:25 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 12:00:26 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 12:00:26 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 12:00:27 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 12:00:27 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 12:00:29 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 12:00:33 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 12:00:33 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 12:00:34 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 12:00:34 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 12:00:35 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 12:00:43 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 12:00:43 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 12:00:54 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 12:01:04 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:01:05 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:01:06 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 12:01:07 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 12:01:07 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:01:11 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:01:12 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 12:01:20 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 12:01:22 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 12:01:30 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 12:01:32 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:01:35 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:01:38 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:01:40 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 12:01:42 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 12:01:43 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 12:01:44 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 12:01:46 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 12:01:48 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 12:01:50 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 12:01:52 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 12:01:52 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 12:02:08 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 12:02:10 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 12:02:13 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 12:02:17 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 12:02:19 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 12:02:23 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 12:02:24 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 12:02:28 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 12:02:28 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 12:02:43 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:02:43 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 12:02:44 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 12:02:45 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 12:02:45 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 12:02:46 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 12:02:47 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:02:56 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 12:02:56 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 12:02:59 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 12:02:59 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 12:03:00 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 12:03:02 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 12:03:02 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 12:03:08 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 12:03:09 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 12:03:09 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 12:03:11 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)
- 2026-12-06 12:03:23 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 12:03:23 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 12:03:23 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 12:03:23 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 12:03:25 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 12:03:26 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 12:03:26 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 12:03:38 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 12:03:38 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 12:03:38 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 12:03:39 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 12:03:41 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 12:03:41 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 12:04, e4148eb
- 2026-12-06 12:03:51 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:03:53 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:03:58 | FAIL | passwords.opens | the right password opens the note
- 2026-12-06 12:04:00 | FAIL | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:04:00 | FAIL | passwords | script error: Cannot convert argument "h", with value: "", for "SetText" to type "System.IntPtr": "Cannot convert null to type "System.IntPtr"."

## Run 2026-12-06 12:05, e4148eb
- 2026-12-06 12:04:29 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:04:31 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:04:38 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 12:04:40 | FAIL | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:04:40 | FAIL | passwords | script error: Cannot convert argument "h", with value: "", for "SetText" to type "System.IntPtr": "Cannot convert null to type "System.IntPtr"."
- 2026-12-06 12:04:44 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 12:04:45 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 12:04:45 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 12:04:46 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 12:04:46 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 12:04:47 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 12:04:49 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 12:04:49 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 12:04:50 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 12:04:51 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 12:04:52 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 12:04:55 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 12:05:03 | FAIL | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '## Groceries
- [ ] milk
- [x] eggs')
- 2026-12-06 12:05:03 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)

## Run 2026-12-06 12:06, e4148eb
- 2026-12-06 12:05:26 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:05:28 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:05:35 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 12:05:38 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:05:44 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 12:05:46 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 12:05:50 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 12:06:06 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 12:06:13 | PASS | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 12:20, 5d21bc6
- 2026-12-06 12:06:35 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 12:06:37 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 12:06:37 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 41% of sampled pixels differ from the grab with hiding off
- 2026-12-06 12:06:38 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 12:06:42 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 12:06:42 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 12:06:46 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 12:06:53 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 12:07:02 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 12:07:07 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 12:07:07 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 12:07:38 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 12:08:10 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 12:08:17 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:65033/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 12:08:26 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 12:08:33 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 12:08:33 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 12:08:36 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 12:08:52 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 12:09:01 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:65033/hp38)')
- 2026-12-06 12:09:37 | PASS | locktimer.30s | locked 30.4 s after the last input, expected 30 to 31
- 2026-12-06 12:10:43 | PASS | locktimer.1min | locked 60.3 s after the last input, expected 60 to 61
- 2026-12-06 12:12:50 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 12:13:46 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.5 s after the key press (still unlocked: True)
- 2026-12-06 12:13:46 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 12:13:49 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:13:51 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:13:58 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 12:14:01 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:14:07 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 12:14:08 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 12:14:12 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 12:14:29 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 12:14:35 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 12:14:43 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 12:14:57 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 12:15:00 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 12:15:13 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 12:15:38 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 12:15:38 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 12:15:42 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 12:15:45 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 12:15:52 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 12:15:53 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 12:15:54 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 12:15:58 | PASS | tooltips.gear | hovering the gear button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 12:15:59 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 12:16:04 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 12:16:04 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 12:16:07 | PASS | export.file | the markdown file was written
- 2026-12-06 12:16:07 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 12:16:07 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 12:16:10 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 12:16:12 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 12:16:12 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 12:16:12 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 12:16:13 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 12:16:14 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 12:16:15 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 12:16:15 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 12:16:17 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 12:16:17 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 12:16:19 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 12:16:22 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 12:16:30 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 12:16:30 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 12:16:33 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 12:16:35 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 12:16:36 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 12:16:37 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 12:16:37 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 12:16:38 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 12:16:38 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 12:16:40 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 12:16:44 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 12:16:44 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 12:16:45 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 12:16:45 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 12:16:46 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 12:16:54 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 12:16:54 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 12:17:05 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 12:17:15 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:17:16 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:17:17 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 1, rows Plans,Secret, visible editors 1)
- 2026-12-06 12:17:18 | FAIL | open.double-click | a double-click opens the other note (tabs 2, rows Secret)
- 2026-12-06 12:17:18 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:17:22 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:17:23 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 12:17:31 | FAIL | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows New shelf)
- 2026-12-06 12:17:33 | FAIL | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows New shelf)
- 2026-12-06 12:17:41 | FAIL | manage.setup | three notes are put away (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:17:43 | FAIL | manage.rename-note | F2 on Plans renames it to Notes (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:17:49 | FAIL | manage.rename-taken | a taken name is refused ('', rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:17:51 | FAIL | manage.rename-empty | an empty name changes nothing (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:17:53 | FAIL | manage.rename-shelf | F2 on a shelf renames it (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:17:55 | FAIL | manage.delete-note-asks | Del on a note asks (' Delete "Plans"? This can't be undone.') and No keeps it
- 2026-12-06 12:17:56 | FAIL | manage.delete-note | Yes deletes the note and its file (rows WorkDeep,Notes,Plans, files 4 to 3)
- 2026-12-06 12:18:01 | FAIL | manage.delete-shelf-asks | Del on Work asks with a count ('') and No keeps it
- 2026-12-06 12:18:06 | FAIL | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes,Plans, files 3 to 3)
- 2026-12-06 12:18:09 | FAIL | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows New shelf,Notes,Plans)
- 2026-12-06 12:18:10 | FAIL | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu,Notes,Plans)
- 2026-12-06 12:18:11 | FAIL | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes,Plans)
- 2026-12-06 12:18:11 | FAIL | manage.files | the note files left match the notes kept (files 3)
- 2026-12-06 12:18:28 | FAIL | move.setup | setup (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:29 | FAIL | move.drag-note | dragging Plans onto Work moves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:32 | FAIL | move.name-asks | the same name asks (' WorkDeep already holds a note with that name. Move it and rename it?') and No leaves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:38 | FAIL | move.name-renamed | Yes moves it and its name opens for typing (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:41 | FAIL | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:44 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows WorkDeep,-Plans,-Same,Same)
- 2026-12-06 12:18:46 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:53 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused ('', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:18:53 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 12:19:08 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:19:08 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 12:19:09 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 12:19:10 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 12:19:10 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 12:19:11 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 12:19:12 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:19:21 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 12:19:21 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 12:19:28 | FAIL | locklib.write-fails | a rename whose index write fails says so (named True, text '')
- 2026-12-06 12:19:28 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 12:19:29 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 12:19:31 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 12:19:31 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 12:19:36 | FAIL | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:19:37 | FAIL | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:19:38 | FAIL | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:19:40 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 49.69%)
- 2026-12-06 12:19:52 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 12:19:52 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 12:19:52 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 12:19:52 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 12:19:53 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 12:19:55 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 12:19:55 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 12:20:07 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 12:20:07 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 12:20:07 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 12:20:08 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 12:20:10 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 12:20:10 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 12:22, 5d21bc6
- 2026-12-06 12:20:37 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:20:38 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:20:39 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 1, rows Plans,Secret, visible editors 1)
- 2026-12-06 12:20:40 | FAIL | open.double-click | a double-click opens the other note (tabs 2, rows Secret)
- 2026-12-06 12:20:40 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:20:44 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:20:45 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 12:20:53 | FAIL | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows New shelf)
- 2026-12-06 12:20:55 | FAIL | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows New shelf)
- 2026-12-06 12:21:03 | FAIL | manage.setup | three notes are put away (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:21:05 | FAIL | manage.rename-note | F2 on Plans renames it to Notes (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:21:11 | FAIL | manage.rename-taken | a taken name is refused ('', rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:21:13 | FAIL | manage.rename-empty | an empty name changes nothing (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:21:15 | FAIL | manage.rename-shelf | F2 on a shelf renames it (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:21:17 | FAIL | manage.delete-note-asks | Del on a note asks (' Delete "Plans"? This can't be undone.') and No keeps it
- 2026-12-06 12:21:18 | FAIL | manage.delete-note | Yes deletes the note and its file (rows WorkDeep,Notes,Plans, files 4 to 3)
- 2026-12-06 12:21:23 | FAIL | manage.delete-shelf-asks | Del on Work asks with a count ('') and No keeps it
- 2026-12-06 12:21:28 | FAIL | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes,Plans, files 3 to 3)
- 2026-12-06 12:21:31 | FAIL | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows New shelf,Notes,Plans)
- 2026-12-06 12:21:32 | FAIL | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu,Notes,Plans)
- 2026-12-06 12:21:33 | FAIL | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes,Plans)
- 2026-12-06 12:21:33 | FAIL | manage.files | the note files left match the notes kept (files 3)
- 2026-12-06 12:21:50 | FAIL | move.setup | setup (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:21:52 | FAIL | move.drag-note | dragging Plans onto Work moves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:21:54 | FAIL | move.name-asks | the same name asks (' WorkDeep already holds a note with that name. Move it and rename it?') and No leaves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:22:01 | FAIL | move.name-renamed | Yes moves it and its name opens for typing (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:22:03 | FAIL | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:22:06 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows WorkDeep,-Plans,-Same,Same)
- 2026-12-06 12:22:08 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:22:15 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused ('', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:22:15 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 12:22:25 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 12:22:25 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 12:22:31 | FAIL | locklib.write-fails | a rename whose index write fails says so (named True, text '')
- 2026-12-06 12:22:31 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 12:22:32 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 12:22:34 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 12:22:34 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 12:22:40 | FAIL | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:22:40 | FAIL | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:22:41 | FAIL | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:22:43 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 49.69%)

## Run 2026-12-06 12:23, 5d21bc6
- 2026-12-06 12:23:11 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:23:12 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:23:12 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 1, rows Plans,Secret, visible editors 1)
- 2026-12-06 12:23:14 | FAIL | open.double-click | a double-click opens the other note (tabs 2, rows Secret)
- 2026-12-06 12:23:14 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:23:18 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:23:19 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 12:23, 5d21bc6
- 2026-12-06 12:23:35 | FAIL | open | script error: Hushpad could not take the foreground. Leave the keyboard, mouse and other windows alone during the run.

## Run 2026-12-06 12:24, 5d21bc6
- 2026-12-06 12:23:50 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:23:50 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:23:53 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 1, rows Plans,Secret, visible editors 1)
- 2026-12-06 12:23:54 | FAIL | open.double-click | a double-click opens the other note (tabs 2, rows Secret)
- 2026-12-06 12:23:54 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:23:58 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:24:00 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')

## Run 2026-12-06 12:37, 5d21bc6
- 2026-12-06 12:24:23 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 12:24:25 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 12:24:25 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 53% of sampled pixels differ from the grab with hiding off
- 2026-12-06 12:24:27 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 12:24:30 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 12:24:31 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 12:24:35 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 12:24:42 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 12:24:51 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 12:24:55 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 12:24:55 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 12:25:26 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 12:25:58 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 12:26:06 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:62486/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 12:26:15 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 12:26:22 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 12:26:22 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 12:26:25 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 12:26:41 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 12:26:50 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:62486/hp38)')
- 2026-12-06 12:27:26 | PASS | locktimer.30s | locked 30.4 s after the last input, expected 30 to 31
- 2026-12-06 12:28:32 | PASS | locktimer.1min | locked 60.3 s after the last input, expected 60 to 61
- 2026-12-06 12:30:38 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 12:31:34 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.4 s after the key press (still unlocked: True)
- 2026-12-06 12:31:34 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 12:31:37 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:31:39 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:31:47 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 12:31:49 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:31:55 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 12:31:57 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 12:32:01 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 12:32:18 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 12:32:24 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 12:32:32 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 12:32:45 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 12:32:48 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 12:33:01 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 12:33:27 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 12:33:27 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 12:33:31 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 12:33:34 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 12:33:40 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 12:33:41 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 12:33:42 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 12:33:47 | PASS | tooltips.gear | hovering the gear button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 12:33:48 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: '(shown, text not readable)'
- 2026-12-06 12:33:52 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 12:33:52 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 12:33:56 | PASS | export.file | the markdown file was written
- 2026-12-06 12:33:56 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 12:33:56 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 12:33:59 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 12:34:00 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 12:34:00 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 12:34:01 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 12:34:01 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 12:34:02 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 12:34:04 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 12:34:04 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 12:34:06 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 12:34:06 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 12:34:07 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 12:34:11 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 12:34:18 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 12:34:18 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 12:34:21 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 12:34:24 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 12:34:24 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 12:34:25 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 12:34:26 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 12:34:27 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 12:34:27 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 12:34:28 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 12:34:33 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 12:34:33 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 12:34:33 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 12:34:34 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 12:34:34 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 12:34:42 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 12:34:42 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 12:34:54 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 12:35:04 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:35:04 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:35:05 | FAIL | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 1, rows Plans,Secret, visible editors 1)
- 2026-12-06 12:35:06 | FAIL | open.double-click | a double-click opens the other note (tabs 2, rows Secret)
- 2026-12-06 12:35:06 | FAIL | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:35:10 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:35:12 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 12:35:19 | FAIL | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows New shelf)
- 2026-12-06 12:35:22 | FAIL | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows New shelf)
- 2026-12-06 12:35:29 | FAIL | manage.setup | three notes are put away (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:35:32 | FAIL | manage.rename-note | F2 on Plans renames it to Notes (rows WorkDeep,-Extra,Plans,Secret)
- 2026-12-06 12:35:37 | FAIL | manage.rename-taken | a taken name is refused ('', rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:35:40 | FAIL | manage.rename-empty | an empty name changes nothing (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:35:42 | FAIL | manage.rename-shelf | F2 on a shelf renames it (rows WorkDeep,-Extra,Notes,Plans)
- 2026-12-06 12:35:44 | FAIL | manage.delete-note-asks | Del on a note asks (' Delete "Plans"? This can't be undone.') and No keeps it
- 2026-12-06 12:35:45 | FAIL | manage.delete-note | Yes deletes the note and its file (rows WorkDeep,Notes,Plans, files 4 to 3)
- 2026-12-06 12:35:50 | FAIL | manage.delete-shelf-asks | Del on Work asks with a count ('') and No keeps it
- 2026-12-06 12:35:54 | FAIL | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes,Plans, files 3 to 3)
- 2026-12-06 12:35:57 | FAIL | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows New shelf,Notes,Plans)
- 2026-12-06 12:35:58 | FAIL | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu,Notes,Plans)
- 2026-12-06 12:35:59 | FAIL | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes,Plans)
- 2026-12-06 12:35:59 | FAIL | manage.files | the note files left match the notes kept (files 3)
- 2026-12-06 12:36:16 | FAIL | move.setup | setup (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:18 | FAIL | move.drag-note | dragging Plans onto Work moves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:21 | FAIL | move.name-asks | the same name asks (' WorkDeep already holds a note with that name. Move it and rename it?') and No leaves it (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:27 | FAIL | move.name-renamed | Yes moves it and its name opens for typing (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:30 | FAIL | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:33 | FAIL | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows WorkDeep,-Plans,-Same,Same)
- 2026-12-06 12:36:34 | FAIL | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:42 | FAIL | move.loop-paste | Work pasted into its own note's shelf is refused ('', rows WorkDeep,-Same,Plans,Same)
- 2026-12-06 12:36:42 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 12:36:56 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:36:57 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 12:36:58 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 12:36:58 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 12:36:59 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 12:37:00 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 12:37:00 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:37:10 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 12:37:10 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 12:37:16 | FAIL | locklib.write-fails | a rename whose index write fails says so (named True, text '')
- 2026-12-06 12:37:16 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 12:37:17 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 12:37:19 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 12:37:19 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 12:37:25 | FAIL | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:37:26 | FAIL | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:37:26 | FAIL | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 12:37:28 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 49.69%)
- 2026-12-06 12:37:40 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 12:37:40 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 12:37:40 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 12:37:40 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 12:37:42 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 12:37:43 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 12:37:43 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 12:37:55 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 12:37:55 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 12:37:55 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 12:37:56 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 12:37:58 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 12:37:58 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 12:38, 5d21bc6
- 2026-12-06 12:38:35 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 12:38:36 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 12:38:37 | PASS | shortcut.new-shows | the hotkey message shows the window again

## Run 2026-12-06 12:52, 0bb72dc
- 2026-12-06 12:38:46 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 12:38:48 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 12:38:48 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 48% of sampled pixels differ from the grab with hiding off
- 2026-12-06 12:38:50 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 12:38:53 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 12:38:54 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 12:38:58 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 12:39:05 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 12:39:14 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 12:39:18 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 12:39:18 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 12:39:49 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 12:40:21 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 12:40:29 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:54995/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 12:40:38 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 12:40:44 | FAIL | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 12:40:44 | FAIL | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (0 file(s) in notes\ changed)
- 2026-12-06 12:40:48 | FAIL | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 12:41:04 | FAIL | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (0 request(s) for /hp38 reached the listener)
- 2026-12-06 12:41:12 | FAIL | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now 'Plain first line')
- 2026-12-06 12:41:49 | PASS | locktimer.30s | locked 30.5 s after the last input, expected 30 to 31
- 2026-12-06 12:42:55 | PASS | locktimer.1min | locked 60.4 s after the last input, expected 60 to 61
- 2026-12-06 12:45:01 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 12:45:57 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.4 s after the key press (still unlocked: True)
- 2026-12-06 12:45:57 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 12:46:00 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 12:46:02 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 12:46:10 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 12:46:12 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 12:46:18 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 12:46:20 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 12:46:24 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 12:46:41 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 12:46:47 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 12:46:55 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 12:47:08 | PASS | recovery.waits-1-2-4 | three wrong recovery keys set waits of 1, 2, 4 seconds
- 2026-12-06 12:47:11 | PASS | recovery.restart-8s | after a restart the fourth wrong key sets count 4 and a 8 second wait
- 2026-12-06 12:47:24 | PASS | recovery.right-key-resets | the right recovery key unlocks and resets the count to 0
- 2026-12-06 12:47:50 | PASS | recovery.erases-on-fifth | the fifth wrong key since the reset erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 12:47:50 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 12:47:54 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 12:47:57 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 12:48:03 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 12:48:04 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 12:48:06 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 12:48:10 | PASS | tooltips.gear | hovering the gear button shows a tooltip: 'Settings (Ctrl+,)'
- 2026-12-06 12:48:11 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: 'Maximize (F11)'
- 2026-12-06 12:48:16 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 12:48:16 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 12:48:19 | PASS | export.file | the markdown file was written
- 2026-12-06 12:48:19 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 12:48:19 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 12:48:22 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 12:48:23 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 12:48:23 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 12:48:24 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 12:48:24 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 12:48:25 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 12:48:27 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 12:48:27 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 12:48:29 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 12:48:29 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 12:48:30 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 12:48:34 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 12:48:41 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 12:48:41 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 12:48:45 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 12:48:47 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 12:48:48 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 12:48:49 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 12:48:49 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 12:48:50 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 12:48:50 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 12:48:51 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 12:48:56 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 12:48:56 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 12:48:57 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 12:48:57 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 12:48:58 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 12:49:06 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 12:49:06 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 12:49:17 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 12:49:27 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 12:49:28 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 12:49:29 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 12:49:30 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 12:49:30 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 12:49:34 | PASS | open.password-opens | its own password opens it
- 2026-12-06 12:49:35 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 12:49:43 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 12:49:45 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 12:49:53 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 12:49:55 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:49:58 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:50:00 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 12:50:03 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 12:50:05 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 12:50:06 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 12:50:07 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 12:50:08 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 12:50:11 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 12:50:13 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 12:50:14 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 12:50:14 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 12:50:31 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 12:50:33 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 12:50:36 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 12:50:40 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 12:50:42 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 12:50:45 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 12:50:47 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 12:50:51 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 12:50:51 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 12:51:05 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:51:06 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 12:51:07 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 12:51:08 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 12:51:08 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 12:51:09 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 12:51:10 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 12:51:19 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 12:51:19 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 12:51:22 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 12:51:22 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 12:51:23 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 12:51:25 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 12:51:25 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 12:51:31 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 12:51:31 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 12:51:32 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 12:51:34 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)
- 2026-12-06 12:51:46 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 12:51:46 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 12:51:46 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 12:51:46 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 12:51:47 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 12:51:49 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 12:51:49 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 12:52:01 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 12:52:01 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 12:52:01 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 12:52:02 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 12:52:04 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 12:52:04 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 12:53, 0bb72dc
- 2026-12-06 12:52:19 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:51514/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 12:52:28 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 12:52:35 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 12:52:35 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 12:52:38 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 12:52:54 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 12:53:03 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:51514/hp38)')

## Run 2026-12-06 16:11, 3bdaf51
- 2026-12-06 15:58:23 | FAIL | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 15:58:25 | FAIL | capture.on | hiding on sets display affinity 0x11 (read 0x0)
- 2026-12-06 15:58:25 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 52% of sampled pixels differ from the grab with hiding off
- 2026-12-06 15:58:26 | FAIL | capture.off-again | hiding off again sets affinity 0x0 (read 0x11)
- 2026-12-06 15:58:29 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 15:58:30 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 15:58:34 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 15:58:42 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 15:58:51 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 15:58:55 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 15:58:55 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 15:59:26 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 15:59:59 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 16:00:06 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:65393/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 16:00:15 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 16:00:22 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 16:00:22 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 16:00:25 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 16:00:41 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 16:00:50 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:65393/hp38)')
- 2026-12-06 16:01:26 | PASS | locktimer.30s | locked 30.2 s after the last input, expected 30 to 31
- 2026-12-06 16:02:32 | PASS | locktimer.1min | locked 60.2 s after the last input, expected 60 to 61
- 2026-12-06 16:04:39 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 16:05:35 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.2 s after the key press (still unlocked: True)
- 2026-12-06 16:05:35 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 16:05:38 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 16:05:40 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 16:05:47 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 16:05:50 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 16:05:56 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 16:05:58 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 16:06:02 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 16:06:19 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 16:06:25 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 16:06:33 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 16:06:49 | FAIL | recovery | script error: Cannot find path 'C:\Users\seth\AppData\Local\Temp\hushpad-checks-recovery-20261206-160625\vault.json' because it does not exist.
- 2026-12-06 16:06:53 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 16:06:56 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 16:07:03 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 16:07:04 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 16:07:05 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 16:07:10 | PASS | tooltips.gear | hovering the gear button shows a tooltip: 'Settings (Ctrl+,)'
- 2026-12-06 16:07:11 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: 'Maximize (F11)'
- 2026-12-06 16:07:16 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 16:07:16 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 16:07:19 | PASS | export.file | the markdown file was written
- 2026-12-06 16:07:19 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 16:07:19 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 16:07:22 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 16:07:24 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 16:07:24 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 16:07:24 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 16:07:25 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 16:07:26 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 16:07:27 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 16:07:27 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 16:07:29 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 16:07:29 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 16:07:31 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 16:07:34 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 16:07:42 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 16:07:42 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 16:07:45 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 16:07:47 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 16:07:48 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 16:07:49 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 16:07:49 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 16:07:50 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 16:07:50 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 16:07:52 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 16:07:56 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 16:07:56 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 16:07:57 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 16:07:57 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 16:07:58 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 16:08:06 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 16:08:06 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 16:08:17 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 16:08:27 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 16:08:28 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 16:08:29 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 16:08:30 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 16:08:30 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 16:08:34 | PASS | open.password-opens | its own password opens it
- 2026-12-06 16:08:35 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 16:08:43 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 16:08:45 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 16:08:53 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 16:08:55 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:08:58 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:09:01 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:09:03 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 16:09:05 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 16:09:06 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 16:09:07 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 16:09:09 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 16:09:11 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 16:09:14 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 16:09:15 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 16:09:15 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 16:09:32 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 16:09:33 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 16:09:36 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 16:09:40 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 16:09:43 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 16:09:46 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 16:09:48 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 16:09:51 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 16:09:51 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 16:10:06 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 16:10:06 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 16:10:07 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 16:10:08 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 16:10:09 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 16:10:09 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 16:10:10 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 16:10:19 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 16:10:19 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 16:10:23 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 16:10:23 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 16:10:23 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 16:10:25 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 16:10:25 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 16:10:31 | FAIL | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 16:10:32 | FAIL | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 16:10:33 | FAIL | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.00%)
- 2026-12-06 16:10:34 | FAIL | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.00%)
- 2026-12-06 16:10:47 | FAIL | panellook.background | the empty part of the panel is the notes-screen background (saw 121212, want 1E1F22)
- 2026-12-06 16:10:47 | FAIL | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 121212, want 2B2D31)
- 2026-12-06 16:10:47 | FAIL | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 16:10:47 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 16:10:48 | FAIL | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 121212)
- 2026-12-06 16:10:49 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 16:10:49 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 16:11:01 | FAIL | panellookhc.background | the empty part of the panel is the notes-screen background (saw 121212, want FFFFFF)
- 2026-12-06 16:11:01 | FAIL | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: 121212, want F0F0F0)
- 2026-12-06 16:11:01 | FAIL | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 16:11:03 | FAIL | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors 121212)
- 2026-12-06 16:11:04 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 16:11:04 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 16:16, 6836c0b
- 2026-12-06 16:15:45 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 16:15:47 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 16:15:47 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 52% of sampled pixels differ from the grab with hiding off
- 2026-12-06 16:15:48 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 16:15:57 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 16:16:01 | PASS | recovery.no-hello-count | two wrong recovery keys without Hello set counts 1, 2 and no wait (until 0, 0)
- 2026-12-06 16:16:04 | PASS | recovery.restart-keeps-count | after a restart vault.json still holds count 2
- 2026-12-06 16:16:05 | PASS | recovery.erases-on-third | the third wrong key without Hello erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 16:16:05 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 16:16:11 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 16:16:11 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 16:16:12 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 16:16:14 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)
- 2026-12-06 16:16:26 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 16:16:26 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 16:16:26 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 16:16:26 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 16:16:28 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 16:16:29 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 16:16:29 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 16:16:41 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 16:16:41 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 16:16:41 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 16:16:43 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 16:16:44 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 16:16:44 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 16:29, 357b988
- 2026-12-06 16:17:04 | PASS | capture.sample-off | the sample opens with hiding off, affinity 0x0
- 2026-12-06 16:17:06 | PASS | capture.on | hiding on sets display affinity 0x11 (read 0x11)
- 2026-12-06 16:17:06 | PASS | capture.grab-hides-window | a screen grab with hiding on no longer shows the settings page, 52% of sampled pixels differ from the grab with hiding off
- 2026-12-06 16:17:08 | PASS | capture.off-again | hiding off again sets affinity 0x0 (read 0x0)
- 2026-12-06 16:17:11 | PASS | winlock.start-unlocked | the sample starts unlocked
- 2026-12-06 16:17:11 | PASS | winlock.session-lock | a Windows session lock locks Hushpad when the timer is on
- 2026-12-06 16:17:15 | PASS | winlock.sleep | sleep (suspend) locks Hushpad when the timer is on
- 2026-12-06 16:17:23 | PASS | winlock.never-on | with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad
- 2026-12-06 16:17:31 | PASS | winlock.never-off | with Never and the setting off, a session lock leaves Hushpad unlocked
- 2026-12-06 16:17:36 | PASS | clipboard.paste | the copied note text is on the clipboard as plain text
- 2026-12-06 16:17:36 | PASS | clipboard.history | kept out of Win+V history and cloud clipboard (formats: #13,ExcludeClipboardContentFromMonitorProcessing=0,CanIncludeInClipboardHistory=0,CanUploadToCloudClipboard=0,#16,#1,#7)
- 2026-12-06 16:18:07 | PASS | clipboard.other-app-kept | Hushpad leaves another app's copy alone after 30 seconds
- 2026-12-06 16:18:39 | PASS | clipboard.cleared-30s | the clipboard is empty 31 seconds after the copy
- 2026-12-06 16:18:46 | PASS | tasks.setup | the link and the open task are the note's first two lines (read '[hp38](http://127.0.0.1:63641/hp38) / - [ ] hp38 box / - [ ] # Hushpad')
- 2026-12-06 16:18:56 | PASS | tasks.hand | the hand shows over the task box (at 8,21) and over the link only with Ctrl (at 8,1)
- 2026-12-06 16:19:02 | PASS | tasks.click-checks | a plain click on the task box turned [ ] into [x]
- 2026-12-06 16:19:02 | PASS | tasks.click-autosaves | the autosave wrote the note within 2 seconds of the click (1 file(s) in notes\ changed)
- 2026-12-06 16:19:06 | PASS | tasks.click-clears | a second plain click turned [x] back into [ ]
- 2026-12-06 16:19:21 | PASS | tasks.ctrl-click-opens | Ctrl+click on the http link opened it in the default browser (1 request(s) for /hp38 reached the listener)
- 2026-12-06 16:19:30 | PASS | tasks.plain-click-caret | a plain click on the link opened nothing (0 request(s)) and placed the caret in it (first line now '[Qhp38](http://127.0.0.1:63641/hp38)')
- 2026-12-06 16:20:06 | PASS | locktimer.30s | locked 30.4 s after the last input, expected 30 to 31
- 2026-12-06 16:21:13 | PASS | locktimer.1min | locked 60.6 s after the last input, expected 60 to 61
- 2026-12-06 16:23:19 | PASS | locktimer.never | with Never, Hushpad stays unlocked after 120 seconds
- 2026-12-06 16:24:15 | PASS | locktimer.typing-restarts | still unlocked 25 s after typing, then locked 30.4 s after the key press (still unlocked: True)
- 2026-12-06 16:24:15 | SKIP | locktimer.5min | run with -Long to spot-check 5 minutes
- 2026-12-06 16:24:18 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 16:24:20 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 16:24:28 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 16:24:30 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 16:24:36 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 16:24:38 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 16:24:42 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 16:24:59 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 16:25:05 | PASS | passwords.set-opens | the password just set opens the note
- 2026-12-06 16:25:13 | PASS | recovery.erase-setting | erase after 5 wrong keys is saved in the vault settings
- 2026-12-06 16:25:17 | PASS | recovery.no-hello-count | two wrong recovery keys without Hello set counts 1, 2 and no wait (until 0, 0)
- 2026-12-06 16:25:20 | PASS | recovery.restart-keeps-count | after a restart vault.json still holds count 2
- 2026-12-06 16:25:21 | PASS | recovery.erases-on-third | the third wrong key without Hello erased the vault (notes left: 0, vault.json present: False)
- 2026-12-06 16:25:21 | PASS | recovery.real-vault-untouched | the real vault folder %APPDATA%\Hushpad is unchanged by the run
- 2026-12-06 16:25:25 | PASS | wrap.default-on | a fresh sample vault has Wrap long lines on
- 2026-12-06 16:25:28 | PASS | wrap.saved-off | turning the switch off is saved in the vault settings
- 2026-12-06 16:25:35 | PASS | shortcut.visible-before | the window is showing before the new shortcut is pressed
- 2026-12-06 16:25:36 | PASS | shortcut.new-hides | Ctrl+Alt+F9, set in settings, hides the window with one press
- 2026-12-06 16:25:37 | PASS | shortcut.new-shows | the hotkey message shows the window again
- 2026-12-06 16:25:41 | PASS | tooltips.gear | hovering the gear button shows a tooltip: 'Settings (Ctrl+,)'
- 2026-12-06 16:25:42 | PASS | tooltips.maximize | hovering the maximize button shows a tooltip: 'Maximize (F11)'
- 2026-12-06 16:25:47 | PASS | export.warns | the dialog warns the file isn't encrypted
- 2026-12-06 16:25:47 | PASS | export.nothing-before-ok | nothing is written before the warning is accepted
- 2026-12-06 16:25:50 | PASS | export.file | the markdown file was written
- 2026-12-06 16:25:50 | PASS | export.image-link | the image link points at a file beside the markdown (Sample%20note%20images/image-1.png)
- 2026-12-06 16:25:50 | PASS | export.image-png | the image file is a PNG
- 2026-12-06 16:25:54 | PASS | library.setup | the sample opens with 3 tabs and 3 note files (saw 3 and 3)
- 2026-12-06 16:25:55 | PASS | library.menu-opens | the tab menu's Move to library... opens the dialog
- 2026-12-06 16:25:55 | PASS | library.opens-empty-top | the name is empty and the top of the library is selected (name '', tree: Library*)
- 2026-12-06 16:25:55 | PASS | library.empty-refused | OK with no name keeps the dialog open and says so ('Type a name for the note.')
- 2026-12-06 16:25:56 | PASS | library.new-shelf | New shelf adds a row and opens its name for typing (rows 2, label editors 1)
- 2026-12-06 16:25:57 | PASS | library.shelf-named | the new shelf is named Work and selected (tree: Library,Work*)
- 2026-12-06 16:25:59 | PASS | library.moved-closes-tab | OK closes the dialog and the tab (tabs now 2)
- 2026-12-06 16:25:59 | PASS | library.note-kept | the note's file is still in notes\ (3 files)
- 2026-12-06 16:26:00 | PASS | library.last-shelf | the shelf used last (Work) is selected and listed beside the top (selected 'Work')
- 2026-12-06 16:26:01 | PASS | library.name-taken | a name used on the shelf, in other case, keeps the dialog open with a message ('That name is already used on this shelf. Pick another name or shelf.'), tabs still 2
- 2026-12-06 16:26:02 | PASS | library.cancel | Cancel closes the dialog and leaves the tab
- 2026-12-06 16:26:05 | PASS | library.one-tab-left | after the second move one tab is left (tabs 1)
- 2026-12-06 16:26:13 | PASS | library.one-tab-new-note | moving the only tab leaves one new empty note (tabs 1, text '')
- 2026-12-06 16:26:13 | PASS | library.files-kept | all moved notes' files stay in notes\ (4 files)
- 2026-12-06 16:26:16 | PASS | close.setup | the sample opens with 3 tabs (saw 3)
- 2026-12-06 16:26:18 | PASS | close.empty-no-question | Ctrl+W on a new empty note closes it with no question (tabs before 4, asked False, after 3)
- 2026-12-06 16:26:19 | PASS | close.text-asks | Ctrl+W on a note with text asks about the library (text ' Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open.', buttons &Yes,&No,Cancel)
- 2026-12-06 16:26:20 | PASS | close.cancel | Cancel keeps the tab (tabs 3)
- 2026-12-06 16:26:21 | PASS | close.x-same-path | the x button on the tab asks the same question
- 2026-12-06 16:26:21 | PASS | close.yes-moves | Yes opens the Move to library dialog
- 2026-12-06 16:26:22 | PASS | close.library-cancel | Cancel in that dialog leaves the tab (tabs 3)
- 2026-12-06 16:26:23 | PASS | close.no-deletes | No deletes the note (tabs 2, files 3 to 2)
- 2026-12-06 16:26:27 | PASS | panel.ctrl-o-opens | Ctrl+O narrows the editor (872 to 578) and the empty panel says how to add a note ('The library is empty. To put a note here, right-click its tab and choose Move to library.')
- 2026-12-06 16:26:27 | PASS | panel.right-side | the panel takes the right side of the window (editor 872 to 578)
- 2026-12-06 16:26:28 | PASS | panel.ctrl-o-closes | Ctrl+O again closes the panel and gives the editor its width back
- 2026-12-06 16:26:28 | PASS | panel.button-opens | the open-book button opens the panel
- 2026-12-06 16:26:29 | PASS | panel.button-closes | the same button closes it
- 2026-12-06 16:26:37 | PASS | panel.tree | the panel shows the shelf with its two notes by name only (rows: Work,-Budget,-Plans)
- 2026-12-06 16:26:37 | PASS | panel.empty-message-gone | the empty message is gone once the library holds notes
- 2026-12-06 16:26:48 | PASS | panel.tooltip-date | a note's tooltip shows its put-away date (saw 'Put away on 2026-12-06', want 2026-12-06)
- 2026-12-06 16:26:59 | PASS | open.setup | two notes are in the library and one tab is open (rows Plans,Secret, tabs 1)
- 2026-12-06 16:26:59 | PASS | open.arrows | Down and Up move the selection (saw Plans, Secret, Plans)
- 2026-12-06 16:27:00 | PASS | open.enter | Enter on Plans opens it as a second tab and the library keeps one note (tabs 2, rows Secret, visible editors 1)
- 2026-12-06 16:27:01 | PASS | open.double-click | a double-click opens the other note (tabs 3, rows )
- 2026-12-06 16:27:01 | PASS | open.password-asked | the password note opens locked and asks for its password
- 2026-12-06 16:27:05 | PASS | open.password-opens | its own password opens it
- 2026-12-06 16:27:07 | PASS | open.offers-old | the dialog offers the name the note had (saw 'Plans')
- 2026-12-06 16:27:14 | PASS | manage.new-shelf-empty | Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows Work)
- 2026-12-06 16:27:16 | PASS | manage.new-shelf-inside | Ctrl+Shift+N inside Work adds Deep under it (rows Work,-Deep)
- 2026-12-06 16:27:24 | PASS | manage.setup | three notes are put away (rows Work,-Deep,-Extra,Plans,Secret)
- 2026-12-06 16:27:26 | PASS | manage.rename-note | F2 on Plans renames it to Notes (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:27:30 | PASS | manage.rename-taken | a taken name is refused (' That name is already used on this shelf. Pick another.', rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:27:32 | PASS | manage.rename-empty | an empty name changes nothing (rows Work,-Deep,-Extra,Notes,Secret)
- 2026-12-06 16:27:34 | PASS | manage.rename-shelf | F2 on a shelf renames it (rows Work,-Deeper,-Extra,Notes,Secret)
- 2026-12-06 16:27:36 | PASS | manage.delete-note-asks | Del on a note asks (' Delete "Secret"? This can't be undone.') and No keeps it
- 2026-12-06 16:27:37 | PASS | manage.delete-note | Yes deletes the note and its file (rows Work,-Deeper,-Extra,Notes, files 4 to 3)
- 2026-12-06 16:27:39 | PASS | manage.delete-shelf-asks | Del on Work asks with a count (' Delete Work and its 1 note and 1 shelf? This can't be undone.') and No keeps it
- 2026-12-06 16:27:40 | PASS | manage.delete-shelf | Yes deletes the shelf, its shelf and its note (rows Notes, files 3 to 2)
- 2026-12-06 16:27:43 | PASS | manage.menu-new-shelf | the menu's New shelf adds a shelf (rows Menu,Notes)
- 2026-12-06 16:27:45 | PASS | manage.menu-rename | the menu's Rename on the row under the pointer renames it (rows Menu2,Notes)
- 2026-12-06 16:27:46 | PASS | manage.menu-delete | the menu's Delete removes the empty shelf (rows Notes)
- 2026-12-06 16:27:46 | PASS | manage.files | the note files left match the notes kept (files 2)
- 2026-12-06 16:28:03 | PASS | move.setup | setup (rows Work,-Deep,-Same,Plans,Same)
- 2026-12-06 16:28:05 | PASS | move.drag-note | dragging Plans onto Work moves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 16:28:07 | PASS | move.name-asks | the same name asks (' Work already holds a note with that name. Move it and rename it?') and No leaves it (rows Work,-Deep,-Plans,-Same,Same)
- 2026-12-06 16:28:11 | PASS | move.name-renamed | Yes moves it and its name opens for typing (rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 16:28:14 | PASS | move.loop-drag | Work onto Deep is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Work,-Deep,-Other,-Plans,-Same)
- 2026-12-06 16:28:17 | PASS | move.cut-paste | Ctrl+X on Other, Ctrl+V on Deep moves it (rows Work,-Deep,--Other,-Plans,-Same)
- 2026-12-06 16:28:19 | PASS | move.drag-shelf-top | Deep dropped below the rows goes to the top (rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 16:28:22 | PASS | move.loop-paste | Work pasted into its own note's shelf is refused (' A shelf can't be moved into itself or one of its own shelves.', rows Deep,-Other,Work,-Plans,-Same)
- 2026-12-06 16:28:22 | PASS | move.files | no note file moved or lost (files 4)
- 2026-12-06 16:28:37 | PASS | search.setup | three notes are put away and the search box shows (rows Work,-Small,Big,Sealed)
- 2026-12-06 16:28:38 | PASS | search.text | text in a note on a shelf matches and keeps the shelf (rows Work,-Small)
- 2026-12-06 16:28:38 | PASS | search.text-case | text matches in any case (rows Big)
- 2026-12-06 16:28:39 | PASS | search.name | a note name matches (rows Sealed)
- 2026-12-06 16:28:40 | PASS | search.shelf | a shelf name matches and keeps what is on it (rows Work,-Small)
- 2026-12-06 16:28:40 | PASS | search.password-text | a note with its own password does not match by its text (rows , message 'Nothing in the library matches.')
- 2026-12-06 16:28:41 | PASS | search.clear | clearing the box shows every row again (rows Work,-Small,Big,Sealed)
- 2026-12-06 16:28:51 | PASS | locklib.setup | a shelf and a note are in the library (rows Work,Kept)
- 2026-12-06 16:28:51 | PASS | locklib.on-disk | no file in the vault folder holds a shelf or note name ()
- 2026-12-06 16:28:54 | PASS | locklib.write-fails | a rename whose index write fails says so (named True, text ' The library couldn't be saved: Access is denied. (os error 5). Nothing was renamed.')
- 2026-12-06 16:28:54 | PASS | locklib.nothing-changed | the rows stay as they were (rows Work,Kept)
- 2026-12-06 16:28:54 | PASS | locklib.search-typed | the search narrows the rows (rows Kept)
- 2026-12-06 16:28:56 | PASS | locklib.rows-gone | the panel is hidden and holds no rows after the lock (0 rows)
- 2026-12-06 16:28:56 | PASS | locklib.search-gone | the search box holds no text after the lock (text '')
- 2026-12-06 16:29:02 | PASS | findpaint.f3-next | the editor shows the new match with no further input (changed share 0.83%)
- 2026-12-06 16:29:03 | PASS | findpaint.f3-next-again | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 16:29:04 | PASS | findpaint.shift-f3-previous | the editor shows the new match with no further input (changed share 0.68%)
- 2026-12-06 16:29:06 | PASS | findpaint.search-all-hit | opening a Search all hit shows the match with no further input (changed share 0.68%)
- 2026-12-06 16:29:18 | PASS | panellook.background | the empty part of the panel is the notes-screen background (saw 1E1F22, want 1E1F22)
- 2026-12-06 16:29:18 | PASS | panellook.selected | the selected row uses the tab strip's selected fill (colors in the rows: 2B2D31,1E1F22,25272B, want 2B2D31)
- 2026-12-06 16:29:18 | PASS | panellook.hover | the hovered row uses the tab strip's hover fill (want 25272B)
- 2026-12-06 16:29:18 | PASS | panellook.no-system-colors | no system blue, white or light gray in the rows (saw )
- 2026-12-06 16:29:19 | PASS | panellook.selected-keeps | the selected row keeps its fill with focus in the editor (colors 2B2D31,1E1F22)
- 2026-12-06 16:29:21 | PASS | panellook.menu | the right-click menu is dark (pixel 44,44,44)
- 2026-12-06 16:29:21 | INFO | panellook.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellook.png, C:\Users\seth\AppData\Local\Temp\hp79-panellook-menu.png
- 2026-12-06 16:29:33 | PASS | panellookhc.background | the empty part of the panel is the notes-screen background (saw FFFFFF, want FFFFFF)
- 2026-12-06 16:29:33 | PASS | panellookhc.selected | the selected row uses the tab strip's selected fill (colors in the rows: F0F0F0,FFFFFF, want F0F0F0)
- 2026-12-06 16:29:33 | PASS | panellookhc.hover | the hovered row uses the tab strip's hover fill (want F0F0F0)
- 2026-12-06 16:29:34 | PASS | panellookhc.selected-keeps | the selected row keeps its fill with focus in the editor (colors F0F0F0,FFFFFF)
- 2026-12-06 16:29:36 | PASS | panellookhc.menu | the right-click menu is light, the system look (pixel 249,249,249)
- 2026-12-06 16:29:36 | INFO | panellookhc.screenshot | C:\Users\seth\AppData\Local\Temp\hp79-panellookhc.png, C:\Users\seth\AppData\Local\Temp\hp79-panellookhc-menu.png

## Run 2026-12-06 17:13, 2f2e7b3, release build, by hand

Seth ran the human list in docs/manual-checks.md on the release build and on the installer built from 2f2e7b3 by tools\build-installer.ps1.

- 2026-12-06 17:13:57 | PASS | human.hello-unlock | the Hello prompt opened on Hushpad's monitor in front of it, and the notes opened
- 2026-12-06 17:13:57 | PASS | human.hello-cancel | after cancelling the prompt Hushpad stayed locked with the reason in red and both buttons, and Hello unlocked it afterward
- 2026-12-06 17:13:57 | PASS | human.password-hello | on a fresh vault: the old vault predated note passwords and refused one until a recovery-key unlock, so it was archived (docs/CLEANUP.md) and setup made a new one. The tab kept its padlock after a Hello unlock
- 2026-12-06 17:13:57 | PASS | human.win-l | Win+L locked with a timer set. With the timer on Never and "Lock when Windows locks or sleeps" off, Hushpad stayed unlocked. The checklist wording was fixed, since the row shows only with the timer on Never
- 2026-12-06 17:13:57 | PASS | human.sleep | sleep from the Start menu locked Hushpad, and Hello unlocked it
- 2026-12-06 17:13:57 | PASS | human.signin | after sign-out and sign-in Hushpad was in the tray, hidden and locked, and Hello unlocked it
- 2026-12-06 17:13:57 | PASS | human.installer-1 | installer-1 passed by hand
- 2026-12-06 17:13:57 | PASS | human.installer-2 | installer-2 passed by hand
- 2026-12-06 17:13:57 | PASS | human.installer-3 | installer-3 passed by hand
- 2026-12-06 17:13:57 | PASS | human.installer-4 | installer-4 passed by hand
- 2026-12-06 17:13:57 | PASS | human.installer-5 | the Yes uninstall removed the vault folder. The first restore brought back an October vault because the backup copy nested inside an old Desktop\Hushpad-backup folder. That was a mistake in the given command, not the app. With today's vault restored, Hushpad opened with Hello

## Run 2026-12-06 18:32, d779b1a
- 2026-12-06 18:31:39 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:31:41 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:31:48 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 18:31:51 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:31:57 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:31:59 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:32:03 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:32:19 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:32:26 | FAIL | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 18:33, d779b1a
- 2026-12-06 18:32:35 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:32:37 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:32:44 | FAIL | passwords.opens | the right password opens the note
- 2026-12-06 18:32:47 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:32:53 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:32:55 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:32:59 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:33:16 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:33:26 | PASS | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 18:34, d779b1a
- 2026-12-06 18:33:36 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:33:38 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:33:45 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 18:33:48 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:33:54 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:33:56 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:34:00 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:34:16 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:34:27 | PASS | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 18:35, d779b1a
- 2026-12-06 18:34:30 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:34:32 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:34:40 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 18:34:42 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:34:49 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:34:50 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:34:54 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:35:11 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:35:21 | PASS | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 18:36, d779b1a
- 2026-12-06 18:35:28 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:35:30 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:35:40 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 18:35:42 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:35:49 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:35:50 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:35:54 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:36:11 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:36:21 | PASS | passwords.set-opens | the password just set opens the note

## Run 2026-12-06 18:37, d779b1a
- 2026-12-06 18:36:25 | PASS | passwords.locked-panel | a password note shows its password field and no text until unlocked
- 2026-12-06 18:36:27 | PASS | passwords.wrong-stays-locked | a wrong password leaves the note locked
- 2026-12-06 18:36:37 | PASS | passwords.opens | the right password opens the note
- 2026-12-06 18:36:40 | PASS | passwords.relock | Lock this note shows the password field again with no text
- 2026-12-06 18:36:46 | PASS | passwords.recovery-key | the 24 word recovery key opens the note
- 2026-12-06 18:36:48 | PASS | passwords.remove-warns | Remove password asks first
- 2026-12-06 18:36:52 | PASS | passwords.removed | after Remove password the tab menu offers Set a password again (two password fields showed)
- 2026-12-06 18:37:08 | PASS | passwords.set | a password set from the tab menu locks the note when asked
- 2026-12-06 18:37:19 | PASS | passwords.set-opens | the password just set opens the note
