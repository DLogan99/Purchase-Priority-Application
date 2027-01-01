# File check-out and check-in

Only one agent may change a file at a time, on any branch. This applies to every role and tool, including sub-agents and cloud agents. Reading and reviewing need no check-out.

The log is [issue #83](https://github.com/DLogan99/Purchase-Priority-Application/issues/83). Each check-out is one comment there.

## Check out

1. List every file you will create, edit, rename or delete, including generated ones such as `Cargo.lock`. For a rename, list both the old and new paths. Use exact paths from the repository root, not folders or wildcards.
2. Read **all** comments in the log. If an open check-out lists any of your files, stop: do not post. Ask on that check-out's task issue, or ask the project manager.

   This lists every open check-out with its ID:

   ```sh
   gh api --paginate "repos/DLogan99/Purchase-Priority-Application/issues/83/comments?per_page=100" --jq '.[] | select(.body | startswith("CHECKED IN") | not) | "\(.id)\n\(.body)\n"'
   ```

   Without `gh`, make sure you read every page.
3. Post one comment for the whole list:

   ```text
   CHECKED OUT
   Agent: <role and tool, plus a session or task name if several are running>
   Task: #<issue>
   Branch: <branch>
   Files:
   - `path/to/file`
   ```

4. Note the ID of the comment you just posted (the number at the end of its link). Wait 10 seconds, then read all the comments again. You hold the files only if your comment is there and no open check-out with a **lower ID** lists any of them. The lower ID wins.
5. If you lost, edit your comment to start with `CHECKED IN`, add `Result: withdrawn`, and go back to step 2 when the files are free. Never start on only some of the files.
6. Fetch, and make sure your branch contains the latest `master`. Then start editing.

## While you hold files

- Before each commit, check that your comment is still open and in your name, and that you hold every file you changed. If your files were released, stop and ask the project manager. Files that only come in by merging `master` need no check-out, but a file you edit to resolve a conflict does.
- If you need another file, post a new check-out comment and follow all the steps above again, including step 6. Never add files to an existing comment or reopen a checked-in one: that would jump the queue. If the file is taken, ask the project manager instead of waiting while you hold files.
- To hand work over, edit the `Agent` line once the next agent has agreed. The files stay checked out.

## Check in

Check in when the change is **merged or dropped**, not when you stop typing or open a pull request. Until then, another branch could still change the same file.

Edit every open comment for that branch: change the first line to `CHECKED IN` and add `Result: merged in #<PR>` or `Result: dropped`. The agent that merges or closes the pull request does this. If the human does it, the project manager checks the files in.

## Special cases

- **Stuck check-out:** only the project manager or human may release another agent's files. First check that the agent has stopped, and look at its branch and pull request for unfinished work. Record the reason on the `Result` line. Age alone is not a reason.
- **No access to the log:** do not edit. Ask the project manager to check the files out in your name.
- **Dispatching:** give each agent its file list. Do not run two agents at once on tasks that share a file.
- **Shared folder:** agents working at the same time each use their own clone or worktree.
