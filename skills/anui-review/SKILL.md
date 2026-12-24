---
name: anui-review
description: Hand finished UI work to a person with images, faults, gaps and the source diff on one page, and act on their decision. Use when a view is verified and needs approval, or to read what a reviewer asked for.
license: MIT OR Apache-2.0
---

# Hand over for review

1. Verify first (`anui-verify`). Do not ask a person to find faults that a check can find.

2. Create the page. Quote the request in the person's own words:

   ```bash
   anui review create --intent "Add a dialog that asks before deleting" scenarios/delete.json
   ```

3. Give the person the path to `index.html`. Say what failed, and what was `unsupported` or `not_run`. Do not summarize those away.

4. Stop and wait. The person decides in their terminal with `anui review approve` or `anui review request`.

5. Read the decision:

   ```bash
   anui review status --json
   ```

| State | What to do |
|---|---|
| `approved` | Done |
| `changes_requested` | Work through `requests`. Each names an element. `must` before `should`. Then start again at step 1 |
| `stale` | Something changed after the decision. Create a new page |
| `none` | Nobody has decided. Wait |

## Rules

- Never run `anui review approve` or `request`, never fake a terminal for them, and never write `approval.json`. The decision belongs to the person.
- Do not change the source between creating the page and the decision. It would make the decision stale.
