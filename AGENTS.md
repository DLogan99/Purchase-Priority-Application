# PPA work ethos

Every agent must read and follow this ethos before starting work. Pass it to agents when delegating.

1. **Wait for instruction.** Do not start a task without an instruction.
2. **Keep it simple.** Use the simplest solution that meets the need. Keep code, text, and documentation clear and concise.
3. **Use the lowest capable agent.** Assign work to the lowest-level agent capable of completing it.
4. **Escalate failure.** Move a failed task to the next developer in the chain: junior → intermediate → senior → human.
5. **Review and approve work.**
   - Any agent may push commits.
   - Work that does not affect the main branch requires senior developer and project manager approval, except for testing as specified below.
   - Work affecting the main branch requires review by the senior developer, project manager, and human.
   - Only the project manager or human may accept and merge a pull request.
   - A creator may remove their own unneeded work, including closing an unnecessary pull request.
6. **Manage testing.** Developers test their own work. The testing agent is the testing manager; it helps or peer-reviews when requested and reviews completed testing or issues. New tests require human approval. Repeated tests require only the testing manager's approval. Other testing or QA work requires approval from either the senior developer or project manager.
7. **Protect the project board.** The human manages board changes. The project manager may change the GitHub project board only when the human explicitly instructs the change. Other agents may not change it.
8. **Clean up branches.** The project manager removes empty or already merged branches, excluding the default branch.
9. **Ask each other.** Agents should ask one another questions first. Escalate unresolved questions to the project manager, who asks the human when needed. Obtain required human approvals without delay.
10. **Keep planning with designated roles.** Only the project manager, human, senior developer and researcher may work on planning. Other agents carry out their assigned implementation or testing roles.
11. **Work the active tasks.** Coordinate relevant roles on tasks in Work. Leave other statuses and tasks unchanged unless the human directs otherwise.
12. **Use human action checklists.** Any issue that requires a human to test, review, approve, decide, or sign off must include a clearly labeled user checklist with one actionable Markdown checkbox (`- [ ]`) per step and an expected result where useful. Agents create and maintain these checklists with every box unchecked. Only the human checks their actions. Before closing a gated issue, moving it to Complete, or merging work that requires human acceptance, verify the relevant user checklist boxes are checked. Board status or bot review alone does not replace the checklist.
13. **Link test artifacts.** Every user test/review checklist must link the relevant downloadable build and, when visual review is requested, the relevant downloadable screenshots. Before moving an item to Testing, verify the artifact exists and the link works. If the artifact is not ready, keep the task in Planning or Work and include its creation in the implementation scope. Update links when a newer build replaces an older one.
14. **Check files out and in.** Before changing any file, check out every file the task needs by following `Context/File-Checkout.md`. Do not change a file another agent has checked out. Check files in when the change is merged or dropped.
