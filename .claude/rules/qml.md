---
paths:
  - "shell/**/*.qml"
---

# QML

## Guide

- https://doc.qt.io/qt-6/qml-codingconventions.html

Consult it when making a decision it covers. Do not read it end to end, and do
not copy it into this repo — a local summary of an upstream guide is a second
source of truth and it will drift.

Where the guide and this file disagree, this file wins. The guide recommends
functions and JavaScript files for longer scripts, and the shell holds neither.

## Style is guidance, not a gate

No build fails over formatting. Match the guide unless there is a stated reason
not to, recorded in an ADR.

## QML is how things look

QML here is, by the owner's answer in `docs/adr/gui-toolkit.md`, "for how things
look and never for working anything out". Python holds every model and every
call to the engine, and QML holds layout, look and motion alone.

Before writing an expression in a QML file, check Anchor 1. If it works a
figure out rather than placing or styling one, it is in the wrong language: the
engine computes it, and the model hands QML text already made.

That part is not style, and the `shell_qml` gate in `scripts/gates.sh` holds
what of it a gate can read: no `function` and no `=>` in a QML file, no
JavaScript file under `shell/`, and no import outside the gate's list, a quoted
path among them. The gate reads text, so the word in a comment or a label is
refused as well; reword it. Arithmetic in an expression is what it cannot read,
and a reviewer holds that.
