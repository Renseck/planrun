# Design: a shouted greeting

Status: approved by Rens.

## Goal

The greeter crate gets `shout(name)`: the greeting for `name` in capital letters.

## Design

- `src/lib.rs`: `pub fn shout(name: &str) -> String`, which returns `greeting(name).to_uppercase()`.
- A unit test: `shout("Rens")` equals `greeting("Rens").to_uppercase()`.
- Nothing else changes.

## Plan

One task, phase `P2`: `P2-T1: shout`. Its gate is `cargo test`.
