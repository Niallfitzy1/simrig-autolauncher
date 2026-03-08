# Contract: Tray Context Menu

**Feature**: System Tray Hello World (`001-tray-hello-world`)
**Date**: 2026-03-08

## Overview

The tray icon exposes a context menu to the user when right-clicked. This document
defines the menu structure, item identifiers, and the behaviour triggered by each item.

## Menu Structure

```
[Right-click tray icon]
├── Print Hello
└── Exit
```

## Menu Items

| ID (internal) | Label | Behaviour | Notes |
|---------------|-------|-----------|-------|
| `menu_print_hello` | Print Hello | Sends a desktop toast notification with title "Hello" and body "Hello from SimRig Auto Launcher!" | Repeatable; no cooldown |
| `menu_exit` | Exit | Terminates the process; removes tray icon | Immediate; no confirmation dialog |

## Behavioural Contracts

- The menu MUST contain exactly these two items in this order.
- Both items MUST respond within 1 second of being clicked.
- Clicking "Print Hello" multiple times in rapid succession MUST NOT crash or freeze
  the application; each click MUST produce one notification.
- Clicking "Exit" MUST result in the tray icon being removed before the process exits.

## Extension Points

Future menu items (e.g., device status, settings, launch controls) MUST be inserted
above the "Exit" item so that "Exit" remains the last item in the menu at all times.
