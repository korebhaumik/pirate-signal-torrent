# Design

This client is the torrent receiver of the Pirate Signal suite. It shares its look with
the [Pirate Signal](https://github.com/korebhaumik/pirate-signal) site, whose own
`DESIGN.md` is the reference for the suite. This file covers how that system works in the
desktop app. The code is in `native/src/design.rs` and `native/src/design/`.

![Library in the dark theme](docs/screenshots/library.webp)

## Principles

1. **One pirate television set.** Torrents are tapes, filters are stations on a dial, and
   swarm health is reception. Extend this idea rather than adding a second one.
2. **Printed, not glossy.** Square corners, 2px borders, and hard shadows. No blur, no
   gradients, no rounded cards.
3. **Color carries meaning.** Each accent has a job. Do not use one only as decoration.
4. **Motion answers something.** It follows an action or reports a wait.
5. **The data stays readable.** Speeds, sizes, and names come before the theme.

## Color

| Name | Value | Used for |
| --- | --- | --- |
| `INK` | `#050505` | Dark canvas, light theme text and borders |
| `PAPER` | `#F2F2EC` | Light canvas, dark theme text and borders |
| `ACID` | `#C6FF00` | Main actions, downloading, strong signals |
| `MAGENTA` | `#FF2EA6` | Discover, seeding, the shadow behind dialogs |
| `VOLT` | `#FFE500` | Waiting, warnings, focus in the dark theme |
| `COBALT` | `#3350FF` | Fills only, and focus in the light theme |
| `ALARM` | `#FF3131` | On air, errors, destructive actions |

Torrent status always uses the same color, through `status_color`: downloading is acid,
seeding is magenta, checking and metadata are volt, errors are alarm, and paused is paper.

**Themes.** Dark is the default. Light prints the same system in ink on paper. `Palette`
derives surfaces, borders, and supporting text for both, so read colors from it instead of
testing the theme in a view. Use `Palette::tone` for accent-colored text and `on(fill)` for
text on a solid fill. Supporting text must stay above 4.5:1 contrast; `faint` is the limit.

![Library in the light theme](docs/screenshots/library-light.webp)

## Type

| Face | Helper | Used for |
| --- | --- | --- |
| Archivo Black | `display` | Headings, headline numbers, main buttons |
| Space Grotesk | default, `bold` | Body text, names, values |
| Space Mono | `mono`, `mono_bold` | Speeds, sizes, small controls, the ticker |

Headings, main buttons, and the ticker are uppercase. Everything else is sentence case.
System and egui fonts follow the bundled ones as fallbacks, so names in other scripts still
appear. Keep them.

## Controls

Reuse the controls in `design.rs`. They already handle both themes, focus, disabled states,
and accessible labels.

| Control | When to use it |
| --- | --- |
| `primary` | The one main action in a view |
| `secondary` | Other actions of the same size |
| `ButtonKind::Danger` | Confirming something destructive |
| `compact` | Actions inside cards |
| `ghost` | Quiet links, such as Details |
| `icon_button` | An icon with a tooltip that names the action |
| `card`, `modal_frame`, `dialog_header` | Containers |
| `field`, `segment`, `rail_tab`, `nav` | Input and navigation |
| `status_pill`, `badge`, `alert`, `progress`, `sparkline`, `facts` | Showing state |

Buttons behave like stamps: they lift off their hard shadow on hover and slam flat when
pressed. Icons are drawn in `design/icons.rs`, not loaded from a font or image.

## The receiver

These parts are in `design/receiver.rs`.

| Part | Rule |
| --- | --- |
| **Dial** | Filters are stations and the red needle marks the active one. Arrow keys, Home, and End tune it. |
| **Snow** | Means "no picture yet". Never put it over finished content. |
| **Test card** | Fills every empty or failed view: color bars, what happened, and a way out. Add snow only while something is still arriving. |
| **Signal meter** | Five bars plus the number. Never show the bars alone. |
| **CRT power-on** | Dialogs open from a white line. |
| **Ticker** | Sits under the header and scrolls away with the page. Hovering holds it. |
| **Hazard stripes** | Mark the printed labels of search results. |

## Motion

- Decoration moves only while the window is focused and the system does not ask for reduced
  motion. The ticker also rests after 15 seconds without input, because every frame redraws
  the whole window.
- Keep moves short. The dialog power-on takes 0.22 seconds and the dial needle 0.45.
- With reduced motion, dialogs open at once and loops stop.

## Layout

- `gutter` lines content up with a 1280px page column. Do not nest two.
- The window opens at 1280 × 820 and can shrink to 820 × 580. Check both. Pages, dialogs, and
  drawers must scroll rather than clip.
- The header, stream monitor, and status deck stay in place. The page scrolls between them.

## Accessibility

- Everything works by keyboard, with a visible focus ring.
- Custom-drawn controls must report a role and label to the system.
- Color is never the only signal. Pair it with text, a number, or an icon.
- Cut long names with an ellipsis and show the full text on hover.

## Voice

Headings can play the pirate broadcast ("Search the airwaves", "On the shelf"). Buttons,
errors, and settings stay plain: say what happened and what to do next.

## Logo

Three stickers at slight angles: the magnet tile, PIRATE, and SIGNAL. The magnet is a
horseshoe facing down that reads as a skull, with its poles as teeth. The same artwork is
drawn in `design/receiver.rs`, `native/assets/brand.svg`, and `scripts/make-icon.swift`.
Change all three together. Narrow headers show the tile alone.
