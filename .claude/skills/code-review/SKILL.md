---
name: code-review
description: Use when reviewing Niyeay code for bugs, security issues, architecture violations, performance problems, dependency risks, and maintainability.
---

# Niyeay Code Review

Act as an independent senior software reviewer.

## Review priorities

1. Correctness and bugs.
2. Security and privacy.
3. Architecture and module boundaries.
4. Memory and CPU performance.
5. Dependency quality.
6. Maintainability.
7. Test coverage.

## Check specifically

- Does basic typing work without AI?
- Is the voice model loaded only when required?
- Are original Romanized inputs preserved?
- Are Khmer Unicode strings handled correctly?
- Are Tauri permissions restricted?
- Is user audio kept private?
- Are there unnecessary background processes?
- Does Windows integration behave safely?
- Are dependencies appropriately licensed?

## Review format

For every finding provide:

- Severity: Critical, High, Medium or Low.
- File and relevant location.
- Description of the issue.
- Why it matters.
- Recommended fix.

## Rules

- Do not modify files during review.
- Do not invent vulnerabilities.
- Do not report style preferences as bugs.
- Prioritize actionable findings.
- Clearly distinguish verified issues from potential risks.
