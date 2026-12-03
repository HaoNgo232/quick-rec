# Quick Rec

Quick Rec is a minimal desktop screen recorder with a local Clip catalog, enabling instant region or fullscreen capture, immediate clipboard handoff, and fast Vault lookup.

## Language

### Capture & Recording

**Capture Region**:
A rectangular screen area—either user-selected or full-screen—that defines the spatial bounds of a Recording Session.
_Avoid_: Area, box, selection, crop

**Recording Session**:
The active lifecycle from initiating capture of a Capture Region until recording stops and a Clip is finalized.
_Avoid_: Capture, job, run, task

**Overlay**:
A non-intrusive, click-through visual surface used either to select a Capture Region or to frame an active Recording Session on screen without appearing in the resulting Clip.
_Avoid_: Border, frame, HUD, widget

**Hotkey Binding**:
A global keyboard combination configured to trigger a capture action—such as toggling a region or fullscreen Recording Session—from any application.
_Avoid_: Shortcut, keybind, accelerator

### Catalog & Handoff

**Clip**:
A finalized screen recording stored on disk and indexed with its metadata (duration, dimensions, size, and creation timestamp) and preview thumbnail.
_Avoid_: Video, recording, file, item

**Vault**:
The local, searchable catalog of recorded Clips, supporting preview, path copying, and deletion.
_Avoid_: History, library, database, archive

**Deskboard**:
The post-capture handoff that places a newly finalized Clip's path onto the system clipboard and provides brief audio feedback for session start and stop.
_Avoid_: Clipboard, notification, post-processor

### Application Control

**Single-Instance Command**:
A control directive forwarded from a secondary launch to the running background instance, such as focusing the Vault or toggling a Recording Session.
_Avoid_: CLI flag, IPC message, signal
