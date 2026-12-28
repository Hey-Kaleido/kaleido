# The camera housing

How big the closed island may be, and why. Checked on December 27, 2026.

Apple does not publish the size of the notch, so the numbers below come from people who measured it. They are a reference to design with, not constants to put in code.

| Mac | Display mode | Housing | Source |
| --- | --- | --- | --- |
| MacBook Pro 16 | 2056 × 1329 | 220 × 38 pt | [Crest](https://crestnotch.app/macbook-notch-dimensions) |
| MacBook Pro 16 | 1728 × 1117, the default | About 185 × 32 pt | Worked out from the row above |
| MacBook Pro 14 | 1512 × 982, the default | 185 × 32 pt, or 179 × 32 pt | [NotchBay](https://notchbay.com/blog/macbook-notch-size/), [Brim](https://github.com/monsefknk/Brim) |
| MacBook Air 13 | 1470 or 1280 wide | 38 or 32 pt high | [Brim](https://github.com/monsefknk/Brim) |

The sources disagree on the 14-inch model, and every display mode changes the size in points. So Kaleido measures it each time the displays change.

## What Kaleido does

- **Width.** The screen minus `auxiliaryTopLeftArea` and `auxiliaryTopRightArea`. Height comes from `safeAreaInsets.top`.
- **With a housing.** 100 points on each side of it, always the same. A long title is cut, so the island never covers more menus.
- **Without one.** The island hugs its content, and its status takes 220 points at most: as wide as the largest housing.
- **"Scale to fit below built-in camera".** macOS reports no housing, and Kaleido behaves as on an external display.

## Displays with a pill

The OLED MacBook Pro of late 2026 has a pill and an island of its own instead of a notch, [according to MacRumors](https://www.macrumors.com/2026/10/28/pill-shaped-macos-27-dynamic-island-macbook-pro/). Nobody has tried Kaleido on one. Two things to check there: whether both islands overlap, and whether the space between the two auxiliary areas is still the camera. Another app tells the pill apart [by its width](https://github.com/vorssaint/vorssaint-utils/issues/3998), under about three times the height of the menu bar.
