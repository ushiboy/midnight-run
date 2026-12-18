# Page UI

The page around the 256×224 game screen adapts to the available input device.

## Layouts

Devices reporting `pointer: coarse` use the touch layout: a virtual gamepad, a help button, and a sound toggle. Other devices use the desk layout, with Help and Sound buttons in the toolbar.

## Help dialog

The dialog appears at startup unless “Don't show on start” was selected. It contains control instructions and any available installation instructions. The desk layout includes keyboard key names. The touch layout includes **Tell a friend**.

## Installation

An install banner appears when the browser offers installation. On iPhone and iPad, the help dialog explains how to add the page to the home screen.

## Tell a friend

This section appears only in the touch layout, inside the help dialog. It displays the game's top page URL without the current query or tracking parameters. The Share button opens the OS share sheet when available; otherwise Copy link writes the URL to the clipboard. If sharing or copying fails, the section reports the failure and keeps the URL selectable. Cancelling the share sheet gives no status message.

Show QR code expands a QR code for the same URL; it is collapsed by default. The section and the shared message explain that a link opened inside an app such as LINE should be reopened in Safari or Chrome to install it.

## Sound

The sound toggle switches game sound effects on and off in either layout.
