# File check-out and check-in

Only one agent may change a file at a time, on any branch. This applies to every role and tool, including sub-agents and cloud agents. Reading and reviewing need no check-out.

The log is [issue #83](https://github.com/DLogan99/Purchase-Priority-Application/issues/83). Each check-out is one comment there.

## Check out

1. List every file you will create, edit, rename or delete, including generated ones such as `Cargo.lock`. Use exact paths from the repository root, not folders or wildcards.
2. Read **all** comments in the log. If an open check-out lists any of your files, stop: do not post. Ask its agent or the project manager.
3. Post one comment for the whole list:

   ```text
   CHECKED OUT
   Agent: <role and tool, plus a session or task name if several are running>
   Task: #<issue>
   Branch: <branch>
   Files:
   - `path/to/file`
   ```

4. Read all the comments again. You hold the files only if your comment is there and no **earlier** open check-out lists any of them. The earlier comment wins.
5. If you lost, edit your comment to start with `CHECKED IN`, add `Result: withdrawn`, and go back to step 2 when the files are free. Never start on only some of the files.
6. Fetch, and make sure your branch contains the latest `master`. Then start editing.

## While you hold files

- Before each commit, compare the changed files with your list. Commit only files you hold.
- If you need another file, check it out first with a second comment. If it is taken, ask the project manager instead of waiting while you hold files.
- To hand work over, edit the `Agent` line once the next agent has agreed. The files stay checked out.

## Check in

Check in when the change is **merged or dropped**, not when you stop typing or open a pull request. Until then, another branch could still change the same file.

Edit your comment: change the first line to `CHECKED IN` and add `Result: merged in #<PR>` or `Result: dropped`. Whoever merges or closes the pull request makes sure this is done.

## Special cases

- **Stuck check-out:** only the project manager or human may release another agent's files. First check that the agent has stopped, and look at its branch and pull request for unfinished work. Record the reason on the `Result` line. Age alone is not a reason.
- **No access to the log:** do not edit. Ask the project manager to check the files out in your name.
- **Dispatching:** give each agent its file list. Do not run two agents at once on tasks that share a file.
- **Shared folder:** agents working at the same time each use their own clone or worktree.
