# SnakeGPT

A small browser game about quick reflexes. Catch the red box with your mouse before it fades away.

This is a replay of [the 2023 SnakeGPT session](https://github.com/vishnuharidas/snake-gpt), in which Vishnu Haridas built the game by prompting GPT-4. Here, the original prompts went to Claude Opus 5.6, while a second Claude secretly broke the code between turns. [TRANSCRIPT.md](TRANSCRIPT.md) has the whole session.

The game ended up as a small Rust web server with no dependencies. The server keeps the score and picks the red box, and the page sends it a request for every catch or miss.

## Run the game

You need [Rust](https://www.rust-lang.org/tools/install) and a modern desktop browser.

```bash
cargo run
```

Then open <http://127.0.0.1:3030>. Press Ctrl+C in the terminal to stop the server.

The game is played by hovering, so you need a mouse or trackpad. The grid is about 1150 pixels wide, so use a window at least that wide. The server runs one game at a time, so play in one tab only.

## How to play

1. Find the red box in the grid.
2. Move your mouse over it before it fades away. You have 3 seconds.
3. Each red box you catch scores 1 point, and a new one appears right away.
4. If you miss one, your score goes back to 0 and another red box appears.
5. Catch 30 in a row to win. Every box then turns into a circle and flies off the screen. Reload the page to play again.

Every box you pass over turns blue, then fades back to gray 2 seconds after your mouse leaves it. This leaves a trail behind your mouse, but does not affect your score.

## Change the game

Everything is in `src/main.rs`. Restart the server after a change.

| Setting | Where | Default |
| --- | --- | --- |
| Grid size | `BOXES` in the Rust code, `COLS` and `ROWS` in the page script, and the column count in the `#grid` style | 48 x 30 |
| Time to catch a red box | `animation: fade 3s` in the `.box.red` style, and the `3000` in `post()` in the page script | 3 seconds |
| Score needed to win | `WIN_SCORE` in the Rust code | 30 |
| Time a box stays blue | `UNCHECK_DELAY` in the page script | 2000 ms |

If you change the time to catch a red box or the score needed to win, update the instructions text on the page too.

## Copyright

Copyright © 2026 first-uninteresting-username. All rights reserved.
