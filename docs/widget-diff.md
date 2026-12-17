# Widget diff (U-01)

Historical record for 0.2.0; not kept in step with current code.

Yeager `crates/app/ui/widgets.slint` (15 components) against the kit `ui/widgets.slint` at this branch tip. Property and callback names only. `identical` means the same names and types. `kit-wins` means the kit already has the Yeager member plus more. `yeager-only` is absent from the kit. `kit-only` is a kit component Yeager does not have.

| Widget | Verdict |
| --- | --- |
| Switch | kit-wins. Kit adds `focus-noted` and `has-focus`. |
| GroupBox | identical |
| RowSeparator | identical |
| Row | identical |
| ToggleRow | identical |
| Segmented | identical |
| PillButton | kit-wins. Kit adds `loading`, `focus-noted`, `has-focus`. |
| RadioRow | identical |
| Swatch | identical API. Behavior: Yeager selected border is `#ffffff`; the kit uses `Theme.label`. Kit-wins. Not promoted. |
| TextField | kit-wins. Kit adds `enabled`, `edited`, `focus-noted`, `has-focus`. Both draw a 1px `Theme.accent` border while focused. The kit also draws `FocusRing` and elides the placeholder. |
| ValueRow | identical |
| LinkRow | yeager-only. Promoted in this change. `icon`, `title`, `subtitle`, `clicked`, plus the kit focus ring. |
| PowerButton | identical API. Recorded app-local in the naming freeze. The kit export stays. |
| ScrollBar | identical |
| BrandMark | yeager-only (`accent`). Stays app-side. No kit code. |
| Badge | kit-only |
| LinkText | kit-only |
| ProgressBar / ProgressState | kit-only |

## U-03 Swatch and TextField

Not promoted.

UDM calls the kit `TextField` (`import { TextField } from "@cino-ui"`). It does not fork the widget. The hand-drawn placeholder in UDM `app.slint` is an app `TextInput`, because that file notes `placeholder-color` is missing in Slint 1.6. That is app code, not a kit patch.

Yeager's selected swatch border is a hardcoded white. The kit border is `Theme.label`, which stays visible on light and dark. Copying the white border back would be a regression.

UDM sync, regen, and the gui tests run once, from the final kit tip, in the remainder's UDM step. A sync here would be overwritten by the later S7 commits.
