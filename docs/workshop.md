# The Workshop · Ownership pilot

Open **The Workshop** on Home or visit Chapter 4 of the Rust Book. Each lesson has a small model in Book Notes and a matching checkpoint. **Read note** skips the prediction. **Fold** keeps the reading area clear. Neither action affects course completion.

## The learning loop

1. Ask a question about a particular expression. Offer two plausible outcomes. In the checkpoint, keep the explanation behind the prediction or **Read note**.
2. Let the learner inspect the consequence. For example, in **One more read**, try using `r1` between creating and printing `r3`. Step through the conflict and restore the lesson order. The bars represent source order and borrow requirements, never runtime measurements.
3. Return to the editor. Run the authored example and compare the terminal output with the prediction. Keep experiments separate from source, preview and grading.
4. Give a transfer problem with a public example, a conceptual hint, then a concrete hint. Test can fail freely. Submit checks additional cases. Editing clears the current pass while preserving historical credit.
5. Use the discovery map to revisit an idea or try **Dispatch**, the optional chapter project. Correct predictions earn diamonds. Checkmarks record successful submissions. Neither is required to open another lesson.

## Design and authoring

| Surface | Role |
| --- | --- |
| Home | One route into the next undiscovered model. Keep the normal Resume action above it. |
| Book Notes | Persistent controls and a foldable model above the existing reading. Keep the chapter map optional. |
| Checkpoint | A single question and an escape to the note. Restore editor focus on dismissal. |
| Editor and terminal | Preserve source order, cursor scrolloff, command shortcuts, real output and diagnostic jumps. |
| Challenge | Show the task, public example, tests and progressive hints. Distinguish a historical solve from today's draft. |
| Completion | Fill one segment per discovery. After all thirteen, offer the map and optional project. |

Use theme colors from the app palette. The graphite canvas holds the diagram, the panel holds labels, blue marks bindings, green marks reachable values, amber marks the current step and red marks a conflict. Pair every color change with a caption. Keep connector lines thin, labels horizontal, and diagram geometry independent of the editor. The original SVG uses a 144 × 72 viewBox with a two-unit primary stroke and one-unit construction lines. Use the shared type scale, a semibold heading and the learner's code font for expressions.

Use 4 px between related controls, 8 px between explanation and diagram and 12 px between larger sections at default scale. Keep brief state changes within 250–400 ms. Replays run once for 1.5 seconds, then stop requesting frames. Reduced motion retains numbered steps, captions and range controls.

For a new model, use a stable lesson ID and an existing annotated checkpoint. Author a question, alternatives, correct answer, explanation and steps in the scene registry. Keep simulation transitions pure and add a renderer only where the existing diagrams cannot explain the behavior. Check that the text alternative explains each step without the drawing. Verify examples against the actual bundled source. If the learner needs another runnable program, give it a separate lesson and migrate progress.

## Practice across the course path

![The four illustrated course cards in recommended order](../assets/learning-path.png)

The Rust Book teaches the language. Line Ledger applies file handling and testing in a small CLI. GPUI introduces event-driven desktop apps before wgpu adds a rendering pipeline. The order is a suggestion. A returning learner can resume any course.

Every bundled lesson has either an ownership model or a quick check. Once typing is complete, close the terminal to see the quick check below the editor. Choose with Ctrl+1 or Ctrl+2 and retry a missed answer with Ctrl+3. Correct answers stay fixed when you return. A correct answer saves a discovery locally. It leaves typing progress, compiler results and challenge grades alone.

For each new quick check, append a tab-separated row to `codestep/src/tutor/recall.tsv` with the course slug, lesson ID, question, two options, zero-based answer index and explanation. Ask learners to apply one idea to a small change. Explain the mechanism behind the result. Keep both options short enough to fit on a narrow panel.

## Tiled desktops

![The ownership prediction beside the editor in a 944 pixel tile](../assets/ownership-workshop.png)

The workspace reserves space for the preview and accounts for app zoom before choosing panels. Notes appears automatically at 840 available pixels and Files at 1120. Shrinking a window temporarily hides automatic panels. Expanding it restores them. Explicit panel choices last for the session.

![Editor and compact status bar at 640 × 540 and 150% zoom](../assets/compact-workspace.png)

![The buffer task above a Vim draft in a 640 × 540 tile](../assets/compact-challenge.png)

On a narrow tile the task leads the brief. Scroll for interactive examples or use **Hide brief** to give the editor the full height. On a wide desktop, resize the divider to compare the draft with the example.

For desktop regression checks, resize the same window from 640 × 540 through 944 × 760 to 1900 × 1026 and back. Check that Files, Notes and Terminal remain reachable. Repeat with enlarged text and the preview open. In a challenge, check that the brief scrolls independently and Test and Submit stay reachable.

## Release gate

Before extending the pilot, observe at least five Rust beginners. Ask each to predict the borrow conflict, restore the valid order, explain which use matters and solve a fresh measure-then-mutate problem without hints. Ask them to find a second experiment independently and describe anything they mistook for actual program output. Record completion, first point of confusion, hints, explanation accuracy and whether they chose to continue. Keep participant notes anonymous. Revise unclear interactions and repeat the affected tasks.

Check both Graphite and Dracula at narrow and wide desktop widths, default and enlarged zoom, keyboard only, and reduced motion. Verify scrolling in the checkpoint, re-entry from Home, challenge draft restoration and a restart after editing a solved draft. Profile replay on the reference desktop against a 16.7 ms frame budget and check idle frame requests after playback. These human and performance checks remain open until recorded.
