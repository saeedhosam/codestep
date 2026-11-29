# Contributing to CodeStep

> **Pre-Alpha Notice:** CodeStep is in very early development. APIs, course schemas, and UI layouts are actively evolving.

## Running Locally

```bash
cargo run -p codestep
```

## Before Opening a PR

```bash
cargo clippy -p codestep -- -D warnings
cargo test -p codestep
```

## Adding or Updating Courses

Courses live in Supabase (`supabase/migrations/0001_init_courses.sql`). Seedable courses can be exported via:

```bash
cargo run -p codestep --bin seed-export
```

Open a **Course Request** issue if you'd like to propose a new hands-on course!
