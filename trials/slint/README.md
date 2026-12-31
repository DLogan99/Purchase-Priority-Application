# Slint trial (issue #78)

A throwaway trial of the Slint toolkit with two styles that share no layout: a Reactor control console and an Art Deco theatre hall. It is not for merge.

It uses the scoring, budget, date and storage code in `../../src` unchanged. It can list, select, add and reload purchases. It cannot edit, remove, import, export or change settings.

## Run

The trial needs an explicit data file and refuses to open the real register. Use the demo register or a copy of your own:

```sh
cp demo.ppa /tmp/trial.ppa
PPA_DATA_FILE=/tmp/trial.ppa ./PPA-slint-trial-x86_64.AppImage --style deco
```

`--style` or `PPA_SLINT_STYLE` takes `reactor` or `deco`. Set `PPA_SLINT_TRACE=1` to print load and frame times.

## Keys

| Key | Action |
| --- | --- |
| Arrows, Page Up/Down, Home, End | Select a purchase |
| Tab, Shift+Tab | Move between controls |
| Ctrl+N | Add a purchase |
| 0-5 or arrows | Set the focused rating |
| Ctrl+S, Esc | Save or cancel the form |
| Ctrl+T | Switch style |
| Ctrl+R | Reload the file |
| F1 | About, with the Slint credit |

## Licences

Slint is used under its royalty-free licence 2.0, which asks for the `AboutSlint` widget on an About screen reachable from the top level. The fonts in `fonts/` are under the SIL Open Font License 1.1, with each licence beside its font.
