# Desktop settings and appearance

## Settings

One window holds the style and color scheme, the scoring weights, the budget, the reference date, and the **Install desktop icon** action. It shows where the data file is. **Apply** saves the changes.

## Styles

Each style draws its own register, Add and Edit form and About screen, in `desktop/ui/reactor/` and `desktop/ui/deco/`. The menu, settings and other dialogs are shared and take the colors and fonts of the style.

- Reactor is a control console: each purchase is a rod, with gauges for the budget.
- Art Deco is a theater: the selected purchase is on the stage, with the others in rows on both sides.

Modern and Minimal will return later with designs of their own.

## Color schemes

- Reactor: Phosphor (default), Amber and Ice.
- Art Deco: Gilded Noir (default), Emerald, Sapphire, Burgundy and Ivory, which is light.

Everything is bundled for offline use, and keyboard focus and selection stay visible in every scheme.

## Storage

Appearance is saved with the register. Older registers without it use Reactor and Phosphor. The styles of earlier versions still load: Modern and Minimal open in Reactor, Grand Lobby and Medallions in Art Deco. The saved name stays until the user picks another style. A saved scheme that doesn't belong to the style loads as its default.
