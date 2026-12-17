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
10. **Keep planning with designated roles.** Only the project manager, human, senior developer and researcher may work on planning. Other agents may provide requested factual input and carry out assigned implementation work.
11. **Work the active tasks.** Coordinate relevant roles on tasks in Work. Leave other statuses and tasks unchanged unless the human directs otherwise.
