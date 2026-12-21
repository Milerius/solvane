---
name: prompting-claude-opus-5-6
description: Official Anthropic best practices for prompting and steering Claude Opus 5.6 (`claude --model opus`) in long-running agentic coding, documentation, audits, and multi-turn workflows. Load before crafting prompts or invoking Claude Opus 5.6.
---

# Prompting Claude Opus 5.6 (Official Best Practices)

Source: `https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6`

## 1. Calibrate Effort Instead of Over-Prompting Thinking
- Claude Opus 5.6 has **always-on adaptive thinking** and defaults to `high` effort.
- Tune `--effort` (`low` / `medium` / `high` / `xhigh` / `max`) to trade depth vs. latency/cost instead of adding verbose "think step-by-step" boilerplate.
- Use `high` for standard implementation tasks, `xhigh` for deep architecture/security/formal-verification work, and `medium` for fast targeted edits.

## 2. Prevent Terse Omissions in Audits, ADRs, and Full-Record Docs
- Opus 5.6 is more concise by default than prior Opus versions and may shorten lists or omit details when writing long specs, audits, or reviews.
- Whenever a task produces a full-record artifact (ADR, security audit, formal-verification report, architecture review), explicitly include this steering block in the prompt:
  > Do not set yourself a word, page, or item target. Keep each point tight, but never shorten the work by leaving points out: the reader uses it as the full record and will not re-read the sources, so anything omitted is lost to them. Keep any summary short and let the body run as long as the material needs.

## 3. Keep Long-Running Agentic Commands Fast (Parallelize Slow Checks)
- Opus 5.6 excels at long autonomous runs, but sequential slow builds/test suites can stall runs or expire standard 5-minute prompt caches.
- Include explicit execution hygiene in every coding/verification prompt:
  > Make slow commands finish sooner while still running every required test and check. Split independent slow commands (e.g., separate crate tests, Clippy, Node test suites, static validators) so they run concurrently or avoid redundant recompilation.
- For API/unattended workflows with commands exceeding 5 minutes, prefer **1-hour prompt cache TTL** where configurable to avoid mid-run cache misses (~20-25% cost savings).

## 4. Clean Multi-Turn State & Safety Boundaries
- **Preserve conversation prefix immutably** when using the Messages API or resuming sessions with thinking blocks (mutating system prompt, tools, or prior messages mid-stream triggers `400 "bound to a different conversation"`).
- **Pre-authorize safe scope explicitly** (exact worktree path, allowed files, verification commands, and explicit ban on destructive/unrequested actions like `git push` or deleting outside scope) so Opus 5.6 does not stall asking for confirmation on routine local edits.
- Pair with installed **`pdd-kit`** (`pdd-kit@pdd-kit`) for spec-first formal verification (Verus / Lean 4) and **`opengame-gui`** MCP (`https://gui.opengame.io/mcp`) for game UI reference lookup when designing HUD/menus.
