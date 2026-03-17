# well-git

**Well… it's Git.**

A small educational re-implementation of Git built while working through the **Codecrafters "Build Your Own Git"
challenge**.

The goal of this project was to understand Git’s internal architecture by implementing its core plumbing commands from
scratch in Rust.

This is not meant to replace Git. It’s a learning project to explore how Git actually works under the hood.

---

# About the Challenge

This repository was built while completing the [**Codecrafters Build Your Own Git challenge
**](https://app.codecrafters.io/courses/git).

The challenge walks through implementing Git step-by-step, starting from basic object storage and gradually building up
the internal Git object model.

Instead of using Git itself, the challenge requires you to implement:

- Git object storage
- SHA-1 hashing
- Tree structures
- Commit objects
- Object compression
- Packfile decoding
- Repository cloning

It’s a surprisingly effective way to understand Git internals.

---

# Features Implemented

### Repository Setup

- `init` — initialize a `.git` directory

### Object Storage

- `hash-object` — create blob objects
- `cat-file` — read object contents

### Tree Objects

- `write-tree` — create tree objects from the working directory
- `ls-tree` — inspect tree objects

### Commit Objects

- `commit-tree` — create commit objects

These implement Git’s core object model:

```
blob   → file contents
tree   → directory structure
commit → snapshot referencing tree + parent
```

Together these objects form Git’s **content-addressed Merkle DAG**.

---

# Clone Support

The final challenge stage was implementing:

```
git clone
```

Which requires:

- Git Smart HTTP protocol
- packfile parsing
- object unpacking
- repository checkout

That part turned out to be **much harder than expected**.

The clone implementation in this repository was therefore **assisted / vibe-coded** after getting stuck in packfile
parsing.

Everything else in the repository was implemented manually during the challenge.

---

# Running

```
cargo run -- init
cargo run -- hash-object -w file.txt
cargo run -- cat-file -p <hash>
cargo run -- write-tree
cargo run -- commit-tree <tree> -m "message"
cargo run -- clone <url> <directory>
```

---

# What I Learned

Some interesting things about Git:

- Git stores everything as **objects addressed by SHA-1**
- Trees and commits form a **directed acyclic graph**
- Packfiles allow efficient transfer of large repositories
- Git’s internal formats are surprisingly **simple and readable**

---

# Final Thoughts

Building Git from scratch turned out to be one of the best ways to understand how version control systems actually work.

Highly recommend the Codecrafters challenge if you're interested in:

- distributed systems
- storage systems
- Git internals
- building complex tools from scratch

---

**Well… it's Git.**