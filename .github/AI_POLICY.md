# AI Policy

TL;DR:

- AI may only help you learn the code and write patches.
- You must understand every line yourself, without asking an LLM.
- You must disclose all AI use in your PR, in detail.
- No AI agents, and no AI-written PRs, issues or comments.
- No AI art, icons, fonts, sounds or UI design.
- Breaking this may get you permanently banned from future contributions.

## Acceptable Use

This is a *whitelist*, which means if your use is not explicitly
allowed here, it is forbidden.

Acceptable uses of AI include:

- Summarizing code and/or documentation for learning purposes.
- Locally writing patches and/or new features, tests, etc.

### Disclose it

Disclose any AI usage in your PR. If you used it to help you understand
the code, say it. If it wrote a part of the patch, say it.

This disclosure must be explicit and detailed. "Used AI to help" is NOT enough.
Write in detail everything you used AI for.

Not disclosing it, or hiding the extent of AI use destroys trust and will get
you banned.

### Keep your AI on the leash

An AI model must not submit, write the description of, or in any other
way interact with Pull Requests, Issues, or any other developer-facing
communication channel.

### No AI art or design

AI is never allowed for art, icons, fonts, sounds, **and** UI design. Layouts,
mockups and visual decisions must be made by a human.

### Be responsible

All in all, **you** are still responsible for your code, the human. If
there is no human in the chain, your submission is invalid.

Make **sure** to review your code and read through it so that you understand
it. If you don't, do **not** submit it. You can use it for your own purposes,
but we don't want to waste our time on doing all the work for you.

### Understand what you are doing

It is non-negotiable to understand what you are adding/changing with your PR.
This understanding must belong to YOU, and must not come from an LLM.

The following do not constitute understanding:

- Asking an LLM to superficially explain the codebase or the change to you
- Asking the LLM to justify or clarify code it wrote
- Directing the LLM on function names, variable names, or structure - the logic
  is still the LLM's
- Reading code the LLM wrote and finding no obvious errors
- Running unit, integration, or E2E tests against LLM-generated code and seeing green

Can you explain every decision in this PR, the logic, the structure, the
tradeoffs, without consulting an LLM? If no, you do not understand it.

"The AI proposed the logic and wrote the majority of the code, but I supervised
it" is not being in the loop. Supervision is NOT authorship. If the LLM proposed
the logic, the LLM made the decision, the LLM wrote the code, the LLM explained
to you why it's good; you being present while all this happened is not a
substitute for you making it.

An LLM may help explain concepts to you, or even parts of the code; but YOU must
be the one connecting the dots, doing the critical thinking, and planning.
Otherwise, you are NOT in the loop and making such a PR WILL be considered a
violation of the AI policy.

## Penalties and punishments

For minor offenses, ie. submitting code you do not fully understand, we may let
you off with a warning.

For major offenses, ie. a fully autonomous AI agent, AI-generated PR
descriptions, AI-generated issues, we will be issuing permanent bans to Atelier
without questions.

## Acknowledgements

[This policy is based on hyprland's AI Policy.](https://github.com/hyprwm/.github/blob/e283fdf899329d9517d139ec88291cb1475fda51/policies/AI_USAGE.md)
