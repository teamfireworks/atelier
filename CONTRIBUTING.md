# Contributing

## Before You Start

- Small fixes like  typos, obvious bugs, and small UI tweaks can be fast-tracked
  as a pull request.
- Bigger changes, ie. new panels, new features, refactors, should start with a
  message on Discord or a GitHub issue, so we can agree on the approach before
  you spend time on it.

## Principles

### Correctness Over Performance

Write the obviously correct version first. Only optimize where speed is visibly
felt, such as the viewport. Measure before and after.

### Things Belong on Types

If a function is mainly about one type, make it a method or associated function
on that type. Don't create a new type just to hold a function. A function that
needs more than a few arguments should usually take a struct.

## Style Guide

### Design

- RobloxCustom icons for classes.
- Phosphor Icons preferred for the interface.

### Imports

- Don't bother `pub use`-ing. Autocomplete is plenty.
- Usually refer to external crates by path: `egui::Path`
- `use` Atelier's own members
- Group imports into one block

### Egui

- `impl Widget` for small leaf widgets like buttons
- `pub fn show(&mut Ui, FnOnce(&mut Ui))` for container widgets like toolbars
- `pub fn show(&mut Ui)` for widgets that own non-trivial state like the output
- Never ever ever use magic numbers, especially for spacing. Let the theme do
  the work. If the theme doesn't have the value you need, add it there.

### Comments

[Don't write comments.](https://www.youtube.com/watch?v=Bf7vDBBOBUA) This
includes documentation comments, as Atelier isn't used as a library by other
crates, while having its own documentation website. If code needs a comment to
be understood, rename things or restructure it until it doesn't.
