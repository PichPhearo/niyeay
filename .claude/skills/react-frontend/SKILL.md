---
name: react-frontend
description: Use when designing Niyeay desktop UI, React components, keyboard interaction, candidate suggestions, settings, animations, and accessibility.
---

# Niyeay Frontend Engineering

## Stack

- React.
- TypeScript.
- Vite.
- Tailwind CSS.

## Design direction

Niyeay should feel like a modern native desktop productivity application.

Prioritize:

- Simple and clean layout.
- Fast interactions.
- Khmer typography.
- Good Unicode support.
- Keyboard navigation.
- Light and dark themes.
- Accessible controls.

Avoid generic dashboard designs.

## Main interfaces

1. Floating keyboard input.
2. Candidate suggestion panel.
3. Voice typing interface.
4. Settings.
5. Dictionary management.
6. Application status.

## Interaction requirements

- Support automatic Khmer conversion.
- Support candidate selection.
- Preserve Romanized composition.
- Allow keyboard navigation through candidates.
- Avoid losing text when changing focus.
- Handle Khmer Unicode correctly.

## Code standards

- Use functional components.
- Use strict TypeScript.
- Keep components reusable.
- Separate state management from UI.
- Avoid unnecessary re-rendering.
- Avoid oversized components.

Do not implement transliteration algorithms inside React.
Use the Rust engine through typed interfaces.
