# iOS and iPadOS interfaces

Use for native Apple interfaces, including native screens implemented through a shared framework. Prefer the installed framework's system components and the target OS's conventions. A web view retains browser-specific constraints within its native container.

## Navigation and controls

Choose navigation from the task structure: stable top-level destinations, hierarchical drill-down, contextual actions, and temporary tasks have different needs. Reuse the app's established model. Preserve expected Back, dismissal, gesture, and restoration behavior. A sheet's close action must not silently discard unsaved work; make save, failure, cancellation, and discard outcomes clear.

Use native controls and semantic roles where they fit. Keep accessible names and values meaningful, with VoiceOver reading order aligned to the task. Avoid rebuilding system chrome simply to make the app distinctive. Brand can live in content, imagery, accent, and typography without replacing familiar interaction behavior. Use haptics only when available and useful; pair them with visible or accessible feedback.

## Type, space, and adaptation

Use Dynamic Type and layouts that tolerate larger accessibility text sizes. Wrap or restructure content before clipping meaningful labels. Actions must remain reachable with the keyboard open. Respect safe areas and system-managed insets without double-counting them. Account for bars, sheets, rotation, and input devices through the framework's supported APIs.

Apple's basic touch guidance recommends at least 44 by 44 points for controls. Distinguish the visible icon from its tappable area and consult component-specific guidance. Do not reinterpret this as a CSS pixel or physical-pixel rule.

On iPad, use the actual window and input context rather than stretching an iPhone composition. A sidebar or simultaneous list/detail panes can support frequent work; a narrow multitasking window may need sequential navigation again. Keep the selected item, entered data, and task position coherent through transitions. Support keyboard and pointer interactions where applicable instead of assuming every iPad interaction is touch.

Use semantic system colors and materials or tested app tokens that adapt to supported appearances. Honor accessibility preferences, including reduced motion and relevant contrast/transparency settings. Custom brand colors still need contrast verification in their rendered combinations.

## Verification and coverage

Check the primary flow, Back/dismissal, keyboard obstruction, text scaling, supported appearances, and compact/expanded layouts on the target runtime when available. Simulators can establish their observed paths; device-only gestures, haptics, and performance need appropriate device evidence. A screenshot or browser rendition cannot establish VoiceOver behavior or native runtime correctness. Report unavailable checks specifically.

- [Designing for iOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-ios): ergonomics, inputs, and system integration.
- [Designing for iPadOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-ipados): windowing, density, and mixed input.
- [Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility): platform accessibility considerations.
- [UI design tips](https://developer.apple.com/design/tips/): basic touch-target guidance.

Use current component and API documentation for the installed SDK; this reference does not pin an OS aesthetic or prescribe a SwiftUI-only implementation.
