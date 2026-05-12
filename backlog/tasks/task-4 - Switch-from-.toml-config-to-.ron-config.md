---
id: TASK-4
title: Switch from .toml config to .ron config
status: To Do
assignee: []
created_date: '2026-05-12 03:57'
labels: []
dependencies: []
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This format supports a syntax close to rust's own. Use this as our configuration format, instead of TOML.

https://github.com/ron-rs/ron

BLOCKERS:
- Seems like untagged enums are not supported, so we can't define a tree of Node enum values in ron.
<!-- SECTION:DESCRIPTION:END -->
