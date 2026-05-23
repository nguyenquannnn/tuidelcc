# tuidelcc

Ratatui + Rust scheduler scaffold for controlling SuperCollider/SuperDirt with Strudel-style code.

## Current Architecture

1. Input: terminal editor widget (`ratatui` + `crossterm`)
2. Parse/Compile: in-process Strudel engine abstraction (`engine.rs`)
3. Schedule: 50ms scheduler tick + 100ms lookahead (`scheduler.rs`)
4. Dispatch: OSC `/play2` sender over UDP to `127.0.0.1:57120` (`osc.rs`)

## Controls

- Type to edit the code buffer
- `Ctrl-P` compile/push code to scheduler
- `q` or `Esc` quit

## Next Steps

- Replace `BoaEngine` placeholder with real embedded JS execution (Boa or rusty_v8)
- Bundle `@strudel/core` and `@strudel/mini` with `include_str!`
- Convert parsed pattern query results to accurate Hap timing and OSC mapping
