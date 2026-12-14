# ACE visual-system correction

The sibling `ace-visual-system` working tree is the component authority. The portal
now carries an exact, self-contained snapshot of 15 upstream Vue primitives,
semantic CSS, original icon assets and icon metadata (130 hashed source files).
`node scripts/check-ace-vendor.mjs --upstream` verified both snapshot and sibling;
the normal production build checks the recorded hashes without requiring a sibling.

Host shell corrections restore 15px shared typography, semantic light/dark surfaces,
card shadows, accent text and focus colors. The preview badge uses AceBadge; its header wraps without overflow at 320px.
Legacy button, badge, lesson, search and quiz primitive overrides were removed. Product-specific
layout remains in the host; shared controls retain upstream behavior.

Evidence at this checkpoint:

- 43/43 web unit tests: `ace-ui-unit-checkpoint.log`.
- 12 domain-boundary tests include rejection of modified shared icon source;
  the sole metadata exception requires the exact manifest hash.
- Learning/quiz browser checks and mobile proof: `c-visual-system.md`.
- Production build passes: `ace-ui-build-checkpoint.log`.
- Actual editor browser checks: 8/8 pass, `b-native-ace-browser.log`.
- Generated browser checks: 2/2 pass, `c-generated-visual-browser.log`; actual simulation, APAR, Modelica download, numeric controls and mobile layout.
- Actual shell screenshots: `ace-shell-dark.png`, `ace-shell-light.png`.
- Both actual themes report 15px Montserrat, 13 shared buttons, 0 legacy buttons,
  and no page overflow on the Learn route at 1440px.

Editor and generated-control migration now passes the focused integrated build
and browser gates above. This checkpoint does not establish
completion of operator-display rendering or the broader phase acceptance gates.

Follow-up control audit (2026-12-03): native single-select and multiline fields
now share `web/src/native-controls.scss`, using AceTextInput geometry and semantic
focus/disabled states. The generated control-composite format picker now uses
AceField with an explicit label association, removing its separate input style.
Actual browser measurements match ACE focus surface, text, border and 3px ring
in both themes: `ace-ui-native-control-states.json`. Screenshots:
`ace-control-source-light.png` and `ace-control-source-dark.png`.
The focused learning/generated browser flows pass 2/2
(`ace-ui-followup-browser.log`); production build passes
(`ace-ui-followup-build.log`). These checks use the held actual WASM module;
they do not claim completion of pending native feature integration.
All 46 current web unit tests also pass (`ace-ui-followup-unit.log`).

Final editor cleanup removes toolbar hover/disabled overrides of AceButton,
uses theme-aware graph strokes, uses ACE heading/body font roles, and removes
local select/textarea appearance duplicates. Sensor and control-family fields
now have explicit label associations. The initial Montserrat frame-heading
change exposed a genuine long-name overflow (preserved in
`ace-ui-followup-browser.log`); assigning the frame title its ACE heading font
corrected it without changing layout assertions. Final expanded browser gate
passes 7/7 (`ace-ui-followup-browser-final.log`), including long-name wrapping,
48px outlet clearance, transformed zoom, inspector editing, palette drag/undo,
Brick navigation and shared generated/learning flows. Final production build:
`ace-ui-followup-build-final.log`.
