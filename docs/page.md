# Page UI

The page around the 256×224 game screen adapts to the available input device.

## Layouts

Devices reporting `pointer: coarse` use the touch layout: a virtual gamepad, a help button, and a sound toggle. Other devices use the desk layout, with Help and Sound buttons in the toolbar.

## Help dialog

The dialog appears at startup unless “Don't show on start” was selected. It contains control instructions and any available installation instructions. The desk layout includes keyboard key names. The touch layout includes **Tell a friend**.

## Installation

An install banner appears where the browser offers installation, with an install button, and on iPhone and iPad, with the steps to add the page to the home screen. It stays hidden while the help dialog is open and, once closed, does not appear again. The help dialog shows the same install button, or the iPhone and iPad steps.

## Tell a friend

This section appears only in the touch layout, inside the help dialog. It displays the game's top page URL without the current query or tracking parameters. The Share button opens the OS share sheet when available; otherwise Copy link writes the URL to the clipboard. The button is disabled while a share is in progress. If the share sheet fails for a reason other than being cancelled, the URL is copied instead. After a copy, the section shows "Link copied". Only when copying also fails or is impossible does it report the failure, and the URL stays selectable. Cancelling the share sheet gives no status message. When neither the share sheet nor clipboard writing is available, there is no Share or Copy link button, and the section shows only the URL, the Show QR code button and the note.

Show QR code expands a QR code for the same URL; it is collapsed by default. The section and the shared message explain that a link opened inside an app such as LINE should be reopened in Safari or Chrome to install it.

## Sound

The sound toggle switches game sound effects on and off in either layout.
