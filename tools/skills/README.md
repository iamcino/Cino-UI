# Skills

What was learned while building Cino UI, written for people and AI assistants that build with it. One folder per subject, one `SKILL.md` in each.

| Skill | Read it when |
|---|---|
| [cino-ui-design](cino-ui-design/SKILL.md) | You draw, redo or review any screen. Start here |
| [cino-ui-layout](cino-ui-layout/SKILL.md) | You choose what a window, a tray panel, a setup or a landing page shows, and where |
| [cino-ui-material](cino-ui-material/SKILL.md) | You use or change porcelain, glass, paper or ink |
| [cino-ui-motion](cino-ui-motion/SKILL.md) | Something moves, or answers a finger |
| [cino-ui-sound](cino-ui-sound/SKILL.md) | Something makes a sound |
| [cino-ui-logo](cino-ui-logo/SKILL.md) | You draw a logo, an app icon or a tray icon |
| [cino-ui-email](cino-ui-email/SKILL.md) | You write a marketing or survey email |
| [cino-ui-gates](cino-ui-gates/SKILL.md) | You change the kit's own checks in CI |

**Names.** `cino-ui-` and one English word for the subject, lower case, no version and no tool name. The folder and the `name` in the file are the same. A new lesson goes into the skill for its subject; a new skill is for a subject that has none.

**Use them in Claude Code.** One line installs all of them except `cino-ui-gates`, which is about this repository only:

```
/plugin install cino-ui --marketplace iamcino/Cino-UI
```

They follow the main branch of the kit. `claude plugin update cino-ui@cino-ui` in a terminal brings the newest. Claude Code before 2.1.275 needs two steps: `/plugin marketplace add iamcino/Cino-UI`, then `/plugin install cino-ui@cino-ui`.

**With another assistant,** copy the folder of a skill to where it reads skills.
