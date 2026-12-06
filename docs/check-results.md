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
