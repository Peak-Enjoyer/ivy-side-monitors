# IVY Side Monitors

One of the three apps of IVY Toolbox, saved as a whole program that builds on its own.

## Backup rules (set by the user, always follow them)

- **Every change:** commit it and push it to GitHub right away, with a short message in plain words. Do not wait to be asked.
- **Every finished version:** update the version number in the code and in `README.txt`, commit, tag it (`v1.2`), push the tag, and make a GitHub release with an installable `.zip` attached. Always make it a normal release that GitHub shows as "Latest", never a pre-release, and say in its notes what has not been tested.
- **Never upload** passwords, keys, tokens or sign-in files, or original game files. Look through `git status` and `git diff --staged` before every commit. If something like that shows up, stop and tell the user.
- The repository is **public** (set by the user on 2026-12-31): every commit, push and release is visible to anyone, so keep personal data out too. Never change that, never force-push and never delete tags or releases unless the user asks for it.
- To go back to an older version, never rewrite history: bring the old files back with `git restore --source=<tag> -- .` and commit that as a new change.
- Keep `README.txt` correct: what it is, how to install it, how to use it.

## Working on it

- Do not change the source here. Change it in `ivy_light` (IVY Toolbox) next to this folder and run `tools/sync-apps.ps1` there, then commit and push here too.
- `README.txt` and `CLAUDE.md` belong to this project; the script leaves them alone.
