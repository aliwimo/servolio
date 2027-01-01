---
name: "Servolio Studio"
description: "A crisp, contemporary macOS-native developer workspace with cool porcelain surfaces, Graphite Obsidian monochrome actions, and soft modern geometry."
---

## Overview

Servolio Studio is a modern, command-first desktop workspace inspired by contemporary developer tools. It pairs cool porcelain surfaces (`#F7F9FB`) with pure white grouped list containers, subtle hairline dividers, and Graphite Obsidian (`#18181B` / `#27272A`) primary actions so developers can scan machines, jump into projects, and run commands with zero friction.

- **Audience:** Software engineers and devops practitioners managing local repositories and remote SSH hosts.
- **Design Style:** Contemporary macOS Studio — grouped list surfaces, soft `8px`–`12px` corners, subtle ambient elevation, and crisp monospace command badges.

## Colors

Cool neutral porcelain (`#F7F9FB`) and pure white (`#FFFFFF`) elevated cards create effortless depth, paired with Graphite Obsidian (`#18181B`) for primary run actions and vibrant emerald (`#059669`) reserved strictly for online/running status.

- **Primary:** Reserved for primary actions (`Run`, `+ Add Command`, `+ Add Machine`) and focused interactive states.
- **Surface & Containers:** Cool porcelain tonal steps (`surface-container-lowest` `#FFFFFF` for grouped cards and active nav pills, `surface-container-low` `#F2F4F6` for the sidebar and quick terminal bar, `surface-container` `#ECEEF0` for code/command pills).
- **Status:** Semantic `success`, `warning`, and `error` tokens are used strictly for machine online states, running processes, and command failures.

```yaml
colors:
  accent: "#52525B"
  success: "#059669"
  success-container: "#ECFDF5"
  on-success-container: "#065F46"
  warning: "#B45309"
  warning-container: "#FFFBEB"
  on-warning-container: "#78350F"
  light:
    primary: "#18181B"
    on-primary: "#FFFFFF"
    primary-container: "#27272A"
    on-primary-container: "#F4F4F5"
    secondary: "#52525B"
    on-secondary: "#FFFFFF"
    secondary-container: "#F4F4F5"
    on-secondary-container: "#18181B"
    tertiary: "#7F4025"
    on-tertiary: "#FFFFFF"
    tertiary-container: "#9C573A"
    on-tertiary-container: "#FFE5DB"
    error: "#BA1A1A"
    on-error: "#FFFFFF"
    error-container: "#FFDAD6"
    on-error-container: "#93000A"
    background: "#F7F9FB"
    on-background: "#191C1E"
    surface: "#F7F9FB"
    surface-dim: "#D8DADC"
    surface-bright: "#F7F9FB"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F2F4F6"
    surface-container: "#ECEEF0"
    surface-container-high: "#E6E8EA"
    surface-container-highest: "#E0E3E5"
    on-surface: "#191C1E"
    surface-variant: "#E4E4E7"
    on-surface-variant: "#434655"
    outline: "#737686"
    outline-variant: "#E2E8F0"
    inverse-surface: "#2D3133"
    inverse-on-surface: "#EFF1F3"
    inverse-primary: "#D4D4D8"
  dark:
    primary: "#F4F4F5"
    on-primary: "#18181B"
    primary-container: "#27272A"
    on-primary-container: "#F4F4F5"
    secondary: "#A1A1AA"
    on-secondary: "#18181B"
    secondary-container: "#27272A"
    on-secondary-container: "#F4F4F5"
    tertiary: "#F59E0B"
    on-tertiary: "#1C1917"
    tertiary-container: "#451A03"
    on-tertiary-container: "#FDE68A"
    error: "#F87171"
    on-error: "#450A0A"
    error-container: "#7F1D1D"
    on-error-container: "#FECACA"
    background: "#090B0F"
    on-background: "#F4F4F5"
    surface: "#090B0F"
    surface-dim: "#07090C"
    surface-bright: "#272B36"
    surface-container-lowest: "#06080B"
    surface-container-low: "#10131A"
    surface-container: "#161A23"
    surface-container-high: "#1F2430"
    surface-container-highest: "#282E3D"
    on-surface: "#F4F4F5"
    surface-variant: "#1E2430"
    on-surface-variant: "#A1A1AA"
    outline: "#71717A"
    outline-variant: "#262B36"
    inverse-surface: "#F4F4F5"
    inverse-on-surface: "#18181B"
    inverse-primary: "#34D399"
```

## Typography

A clean, uniform developer pairing: **Roboto** for headings, UI labels, and body copy, and **Roboto Mono** for shell commands, paths, ports, and keyboard shortcuts.

```yaml
typography:
  headline-lg:
    fontFamily: "Roboto"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 34px
    letterSpacing: -0.4px
  headline-md:
    fontFamily: "Roboto"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: -0.2px
  title-md:
    fontFamily: "Roboto"
    fontSize: 15px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: -0.1px
  body-md:
    fontFamily: "Roboto"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Roboto"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Roboto"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
  label-sm:
    fontFamily: "Roboto"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 16px
    letterSpacing: 0.3px
  mono-md:
    fontFamily: "Roboto Mono"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "Roboto Mono"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
```

## Layout & Spacing

A **Unified Split Canvas** desktop layout (`1280px` viewport): a `224px` left navigation rail with soft pill active states paired with a fluid main workspace (`max-w-5xl` content column with `32px` padding) and a clean bottom Quick Terminal bar.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 32px
  page-margin: 32px
```

## Elevation & Depth

**Grouped surfaces + soft ambient elevation.** Command lists and settings groups sit inside unified pure-white `rounded-lg` containers with soft `1px` `outline-variant` hairlines and subtle `shadow-sm` lift rather than heavy stacked boxes.

## Shapes

**Soft Modern** geometry: `12px` (`lg`) on grouped list containers, `10px` (`DEFAULT`) on cards, `8px` (`md`) on buttons and inputs, `6px` (`sm`) on command pills and tags, and `9999px` (`full`) for status dots and count pills.

```yaml
rounded:
  sm: 6px
  DEFAULT: 10px
  md: 8px
  lg: 12px
  full: 9999px
```

## Motion & Micro-interaction

Motion is crisp and responsive. Hover highlights and button transitions resolve in `100ms`, while drawer and panel transitions settle in `200ms` with an ease-out curve.

```yaml
motion:
  state-change:
    duration: 100ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 200ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone of voice:** Direct, calm, and technical. Zero marketing fluff.
- **Capitalisation:** Title Case for page headings and primary action buttons (`Run Server`, `Add Machine`); sentence case for descriptions and empty states.
- **Terminology:** `Machine` (never "node" or "instance"), `Project` (never "repo"), `Command` (never "script"), `Process` (for active executions).
- **Action labels:** Verb-first (`Run`, `Add Command`, `Browse Projects`, `Clear`).
- **Numbers & units:** Always `tabular-nums` for uptime, core counts, ports, and command counts.
