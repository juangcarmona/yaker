# Android interfaces

Use for native Android screens, including shared-framework implementations. Follow the app's established Android components and supported SDKs. Material guidance supplies useful roles and patterns; an existing coherent design system can express the brand through those conventions.

## Navigation and controls

Distinguish app navigation, Up within a hierarchy, and system Back. Preserve the expected back stack, including state after returning from a detail or editing task. Support the target runtime's Back behavior rather than adding an iOS-looking back control as a substitute. Unsaved work and failed saves need explicit, recoverable outcomes.

Select navigation components by destinations, available space, and task frequency. A navigation bar can become a rail or drawer as the window changes; do not prescribe a component merely from the device model. Sheets, dialogs, contextual actions, and top-level destinations serve different purposes. Use established components before implementing custom gestures or controls.

Expose semantic names, roles, values, and states for TalkBack and other accessibility services. Keep traversal logical. Content descriptions are useful for meaningful images and unlabeled controls; decorative images should not add reading noise. Avoid duplicate announcements when a component already exposes its label.

## Units, windows, and system UI

Use density-independent units for layout and scale-independent text through the framework's supported facilities. Android's Compose accessibility guidance recommends touch targets of at least 48 by 48 dp. A visible icon may be smaller inside that area; adjacent expanded hit regions must not create ambiguous actions. This guidance is distinct from Apple's points and WCAG's CSS pixel minimum.

Adapt to current window size and relevant device posture, including resizing, multitasking, orientation, and foldables within the shipped scope. Rearrange navigation and panes while preserving selection, scroll position, and in-progress work. Window size alone does not describe hinge occlusion; inspect posture/hinge information when it affects the layout. Keep essential actions available in compact windows.

Handle status/navigation bars, cutouts, edge-to-edge content, and the input method through supported inset APIs. Verify controls and errors remain visible while entering text. Use semantic color roles for surfaces, content, actions, and feedback, checking supported light/dark themes and dynamic colors if the app enables them. Avoid fixed colors that become illegible after adaptation.

Honor system font scaling and reduced/disabled animation preferences through the framework. Test longer translations and large text before treating an overflowing label as a reason to shrink its font. Feedback should remain understandable through more than color, animation, or haptics alone.

## Verification and sources

Exercise the primary task, system Back, keyboard, TalkBack, text scaling, window changes, and supported themes using the available Android runtime. Emulator evidence and physical-device evidence have different coverage. Do not claim device performance or native accessibility from a web preview.

- [Compose accessibility defaults](https://developer.android.com/develop/ui/compose/accessibility/api-defaults): semantics and minimum touch areas.
- [Window size classes](https://developer.android.com/develop/adaptive-apps/guides/use-window-size-classes): decisions based on current window space.
- [Adaptive app guidance](https://developer.android.com/develop/adaptive-apps): adaptive layouts and device configurations.

Resolve framework-specific navigation, inset, and lifecycle APIs from the installed version's official documentation instead of assuming Compose, Flutter, and React Native have identical APIs.
