# Interface verification

Use when reviewing a design or checking an implemented change. Select checks from the task, shipped targets, existing quality requirements, and actual risks. A small label edit needs text fit, vocabulary, and accessible-name checks; a redesigned save flow needs interaction and recovery evidence.

## Establish what the evidence can show

| Evidence | Can support | Does not establish on its own |
| --- | --- | --- |
| Brief, interview, or research record | Supplied goals, constraints, or observations, with their provenance | A claim about all users or an invented preference |
| Source inspection | Structure, token/component use, and potential defects tied to code | Rendered appearance or a successful runtime interaction |
| Rendered captures | Composition, visible content, theme, and layout at the captured state/size | Keyboard behavior, successful saves, or native semantics |
| Exercised flow with recorded outcome | Behavior of that revision, environment, state, and path | Every failure path, device, or deployment |
| Automated accessibility check | The issues that tool can detect under its run conditions | Complete accessibility or a usability study |
| Heuristic review | Reasoned usability concerns and proposed improvements | Observed user success or measured business impact |
| Task-based usability session | What the participants actually did in the studied context | Universal usability or an untested causal improvement |

Identify the actual candidate, route/screen, runtime, configuration, and states behind a consequential claim. Use existing evidence conventions; do not invent commands, test results, viewport captures, or device access. Stale images can inform investigation but cannot confirm the current revision. Missing tools limit verification, not the ability to make a bounded proposal or source review.

## Review the composition

Check that the primary task and current location are clear, related content groups together, and type, contrast, density, and alignment express the intended hierarchy. Look at real content and relevant states, not only an empty component gallery. Check supported light/dark appearances, a compact and an expanded layout where applicable, long labels, and enlarged text. Select actual sizes from supported targets and layout transitions; there is no universal device list.

Review imagery and motion against purpose, legibility, loading, and accessibility preferences. Distinctiveness can be appropriate, but a conventional table, card, or typeface is not a defect without evidence of a problem. Avoid turning a taste preference into a blocking finding.

## Exercise behavior

Walk the main task using relevant touch, pointer, keyboard, or assistive technology. Check navigation and return, focus, input, pending actions, final feedback, and one consequential failure/recovery path when the task loads or changes data. Confirm required actions perform their advertised behavior. Prototype behavior can be local or simulated when requested; distinguish it from a working external integration.

Check that pending work does not appear as empty data, save failure does not announce success, and retry does not unexpectedly duplicate a consequential action. Try content and input conditions likely to break the changed structure. Use existing tests where they inspect the relevant behavior; passing unrelated tests is not flow evidence.

## Report proportionately

For each material finding, give the location or reproduction, observed issue, user consequence, and smallest useful correction. Distinguish an observed defect from a hypothesis needing a user session. Keep inaccessible, failed, and skipped checks visible. Do not describe a proposed check as executed, an automated pass as accessibility certification, or a polished capture as user acceptance.

For future comparisons, freeze the brief, content, starting code, model/runtime, tools, skill bundle, and loading condition. Retain outputs, rendered states, interactions, failures, review criteria, and resource use. Review contract failures separately from visual preference and task efficiency. Repeated matched tasks and independent review provide stronger evidence than a selected before/after image.

- [NN/g usability heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/): a basis for expert review.
- [NN/g usability testing](https://www.nngroup.com/articles/usability-testing-101/): observation of participants doing realistic tasks.
- [W3C evaluation-tool limits](https://www.w3.org/WAI/test-evaluate/tools/selecting/): automated and manual evidence.
