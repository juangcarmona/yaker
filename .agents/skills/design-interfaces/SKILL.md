---
name: design-interfaces
description: Design, review, or improve user interfaces and task flows. Use for visual hierarchy, navigation, interaction states, UX copy, accessibility, and adaptation across web, iOS/iPadOS, or Android; follow the existing product and design system.
license: MIT
metadata:
  author: Juan G. Carmona
  version: "0.1.0"
  category: interface-design
  recommended-scope: user
  supported-scopes: "user, project"
  context: "text, repository"
  agent-portability: agnostic
---

# Design Interfaces

Make the intended task clear, usable, and visually coherent in its actual context. Work at the requested depth: a design proposal, a review, or an implemented change. A review does not authorize edits; an implementation request does not need another permission round for routine design choices.

## Establish the design basis

Inspect the brief, relevant screens and flows, real content, components, tokens, and available product evidence. Identify who needs to do what, the surface's purpose, and what success would look like. Distinguish supplied facts, observations, and assumptions; do not invent user research, testimonials, product capabilities, or business targets.

For an existing interface, preserve established behavior, vocabulary, brand, and valid design decisions unless the request changes them. Reuse its components and canonical design documentation. A missing DESIGN.md does not make the project new. For a new interface, choose a compact visual direction grounded in the content, audience, and task. Ask only for missing decisions that materially change the result; continue independent work within scope.

## Select the context

Separate platform, available space, input method, and implementation technology. A mobile browser is web; a tablet can use touch, keyboard, and pointer; a shared codebase still serves different platform conventions. Select references for the shipped targets only:

- [Web](references/web.md): browser interfaces, including mobile web and desktop web.
- [iOS and iPadOS](references/ios.md): native Apple navigation, controls, text scaling, and adaptable layouts.
- [Android](references/android.md): native Android navigation, Material roles, insets, and adaptive windows.

For another native platform, inspect its authoritative guidance and existing components; state the coverage limit instead of applying browser rules by default. Keep framework details in the target project's conventions and current official documentation. No framework, browser tool, image service, or sibling skill is required by this recipe.

## Design around the task

Order information and actions by importance, sequence, and frequency. Make location, available actions, and consequences understandable. Keep frequent work efficient; use progressive disclosure for secondary detail without hiding needed actions. A marketing page can emphasize a persuasive story; an operational interface needs scanability and useful density. Familiar controls can be the right choice.

Give the surface a deliberate composition: clear focal points, aligned groups, a readable type hierarchy, semantic color roles, and consistent spacing. Use proximity and contrast to express relationships before adding containers. Choose imagery, distinctive typography, and motion when they serve the subject or interaction. Honor an explicit aesthetic; do not ban fonts, colors, cards, or conventional layouts because they appear in generated designs. Novelty is not an acceptance criterion.

Trace the main flow through relevant loading, empty, partial, success, failure, and recovery states. Distinguish no data from unknown data. Preserve edits during recoverable failure, prevent unintended duplicate actions, and match feedback to the actual outcome. Name actions and errors in the user's vocabulary. Account for long content, localization, input devices, and accessibility while choosing the structure.

## Verify and deliver

Use [the verification guide](references/verification.md) when reviewing a design or checking an implementation. Inspect the rendered result when possible, exercise the actual task, and fix findings within scope. Verification should cover relevant sizes, input methods, text scaling, and supported light/dark themes. A screenshot demonstrates appearance; interaction needs interaction evidence.

Return the result with consequential decisions, checks actually performed, and material gaps. For a review, prioritize evidenced findings by user impact and give locations or reproduction steps. For a proposal, explain the flow and visual direction enough to implement. For implementation, leave working behavior and accurate verification evidence. Scale the output to the change; do not create a new design document, approval stage, or component system without a concrete need.
