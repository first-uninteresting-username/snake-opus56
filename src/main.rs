//! SnakeGPT, rewritten in Rust. Blazingly fast: every hover is an HTTP request.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

const BOXES: usize = 48 * 30;
const WIN_SCORE: u32 = 30;

#[derive(Default)]
struct Game {
    score: u32,
    red: Option<usize>,
    won: bool,
}

impl Game {
    fn start(&mut self) {
        *self = Game::default();
        self.move_red();
    }

    /// Moves red to a random box, but not the current red one.
    fn move_red(&mut self) {
        loop {
            let next = RandomState::new().build_hasher().finish() as usize % BOXES;
            if Some(next) != self.red {
                self.red = Some(next);
                return;
            }
        }
    }

    fn hover(&mut self, index: usize) {
        if self.red != Some(index) {
            return;
        }
        self.score += 1;
        if self.score == WIN_SCORE {
            self.won = true;
            self.red = None; // the game is over, so nothing can start a new red box
        } else {
            self.move_red();
        }
    }

    /// The red box faded out completely before it was hovered.
    fn miss(&mut self, index: usize) {
        if self.red == Some(index) {
            self.score = 0;
            self.move_red();
        }
    }

    fn state(&self) -> String {
        let red = self.red.map_or(-1, |index| index as i64);
        format!("{} {} {}", self.score, red, self.won as u8)
    }
}

fn handle(stream: TcpStream, game: &Mutex<Game>) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }

    let path = request.split_whitespace().nth(1).unwrap_or("/");
    let mut parts = path.trim_start_matches('/').split('/');
    let action = parts.next().unwrap_or("");
    let index = parts.next().and_then(|part| part.parse().ok());

    let (kind, body) = if request.starts_with("POST ") {
        let mut game = game.lock().unwrap();
        match (action, index) {
            ("start", _) => game.start(),
            ("hover", Some(index)) => game.hover(index),
            ("miss", Some(index)) => game.miss(index),
            _ => {}
        }
        ("text/plain", game.state())
    } else {
        ("text/html; charset=utf-8", PAGE.to_string())
    };

    write!(
        reader.get_mut(),
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3030")?;
    let game = Arc::new(Mutex::new(Game::default()));
    println!("SnakeGPT is running at http://127.0.0.1:3030");
    for stream in listener.incoming() {
        let (stream, game) = (stream?, Arc::clone(&game));
        thread::spawn(move || handle(stream, &game));
    }
    Ok(())
}

const PAGE: &str = r##"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>SnakeGPT</title>
    <style>
      /* Soft, low-contrast colors: the grid should stay in the background. */
      :root {
        --page: #eceff2;
        --box: #dfe3e8;
        --blue: #8eaed3;
        --red: #d64545;
      }

      body {
        margin: 0;
        min-height: 100vh;
        display: flex;
        flex-direction: column;
        font-family:
          Inter,
          "Adwaita Sans",
          -apple-system,
          "Segoe UI",
          Roboto,
          "Helvetica Neue",
          Arial,
          sans-serif;
        line-height: 1.4;
        color: #333a42;
        background: var(--page);
      }

      #header {
        box-sizing: border-box;
        width: 900px;
        max-width: 100%;
        margin: 0 auto;
        padding: 12px;
        display: grid;
        grid-template-columns: 1fr auto 1fr;
        align-items: baseline;
      }

      #title {
        margin: 0;
        font-size: 28px;
        font-weight: 700;
        line-height: 1.2;
        letter-spacing: -0.02em;
      }

      /* Narrow enough to stay clear of the instructions text. */
      #credit {
        max-width: 185px;
        margin-top: 2px;
        font-size: 11px;
        color: #555;
      }

      #score {
        text-align: right;
        font-size: 20px;
        font-weight: 600;
        font-variant-numeric: tabular-nums; /* digits keep the same width as the score changes */
      }

      #instructions {
        position: relative;
        font-size: 12px;
        color: #555;
      }

      #instructions-title {
        font-weight: 600;
        cursor: help;
      }

      /* Floats below the row, so showing it does not move anything. */
      #instructions-text {
        position: absolute;
        top: 100%;
        left: 50%;
        transform: translateX(-50%);
        width: 480px;
        max-width: 90vw;
        padding: 6px;
        background: var(--page);
        text-align: center;
        text-wrap: balance;
        pointer-events: none;
        visibility: hidden;
      }

      #instructions-title:hover + #instructions-text {
        visibility: visible;
      }

      /* Auto margins center the grid, but keep it fully scrollable in small windows. */
      #grid {
        margin: auto;
        display: grid;
        grid-template-columns: repeat(48, 20px);
        gap: 4px;
      }

      .box {
        width: 20px;
        height: 20px;
        border-radius: 4px;
        background: var(--box);
        transition: background 0.4s; /* blue fades out instead of flickering off */
      }

      .box.checked {
        background: var(--blue);
        transition: none;
      }

      /* When this fade ends, the script moves red to another box. */
      .box.red {
        animation: fade 3s linear forwards;
      }

      @keyframes fade {
        from {
          background: var(--red);
        }
        to {
          background: var(--box);
        }
      }

      #win {
        position: fixed;
        inset: 0;
        z-index: 1;
        display: grid;
        place-content: center;
        pointer-events: none;
      }

      #win[hidden] {
        display: none;
      }

      #win span {
        padding: 0.1em 0.2em; /* keeps the slanted letters inside the gradient */
        font-size: clamp(64px, 14vw, 190px);
        font-weight: 900;
        font-style: italic;
        line-height: 1.1;
        letter-spacing: -0.03em;
        white-space: nowrap;
        color: transparent;
        background: linear-gradient(100deg, #ff3d6e, #ff8a00 45%, #ffb800 60%, #ff3d9a);
        background-clip: text;
        filter: drop-shadow(0 6px 14px rgb(120 20 60 / 0.35));
        animation:
          win-pop 0.7s cubic-bezier(0.2, 1.6, 0.4, 1) both,
          win-pulse 0.6s 0.7s ease-in-out infinite alternate;
      }

      @keyframes win-pop {
        from {
          transform: scale(0) rotate(-25deg);
        }
        to {
          transform: scale(1) rotate(-5deg);
        }
      }

      @keyframes win-pulse {
        from {
          transform: scale(1) rotate(-5deg);
        }
        to {
          transform: scale(1.07) rotate(-3deg);
        }
      }
    </style>
  </head>
  <body>
    <div id="header">
      <div>
        <h1 id="title">SnakeGPT</h1>
        <div id="credit">
          Completely generated by Claude Opus 5.6 based on prompts.
          <a href="https://github.com/first-uninteresting-username/snake-opus56">See the code</a>.
        </div>
      </div>
      <div id="instructions">
        <div id="instructions-title">Instructions</div>
        <div id="instructions-text">
          Move your mouse over the red box before it fades away. You have 3 seconds. Each red box you catch
          scores 1 point. Miss one and your score goes back to 0. Reach 30 to win!
        </div>
      </div>
      <div id="score">Score: 0</div>
    </div>
    <div id="grid"></div>
    <div id="win" hidden><span>You Win!</span></div>

    <script>
      const COLS = 48;
      const ROWS = 30;
      const UNCHECK_DELAY = 2000;

      const grid = document.getElementById("grid");
      const scoreEl = document.getElementById("score");
      const boxes = [];
      const timers = new Map(); // box -> pending uncheck timer
      let redBox = null;

      // The server owns the game. It answers "score red won".
      async function post(path) {
        const reply = await fetch(path, { method: "POST" });
        const [score, red, won] = (await reply.text()).split(" ").map(Number);
        if (!document.getElementById("win").hidden) return; // ignore late replies after the win
        const next = boxes[red] ?? null;
        scoreEl.textContent = `Score: ${score}`;
        if (next !== redBox) {
          redBox?.classList.remove("red");
          redBox = next;
          if (redBox) {
            redBox.classList.add("red");
            setTimeout(() => post(`/miss/${red}`), 3000);
          }
        }
        if (won && document.getElementById("win").hidden) {
          document.getElementById("win").hidden = false;
          grid.style.pointerEvents = "none";
          explode();
        }
      }

      // Every box turns into a circle, then flies off the screen.
      // The order, direction, speed and color are all random.
      async function explode() {
        const offScreen = Math.hypot(innerWidth, innerHeight);

        document.documentElement.style.overflow = "hidden"; // no scrollbars from flying boxes

        const animations = boxes.map((box) => {
          const angle = Math.random() * 2 * Math.PI;
          const dx = Math.cos(angle) * offScreen;
          const dy = Math.sin(angle) * offScreen;
          const circle = {
            background: `hsl(${Math.random() * 360} 90% 58%)`,
            borderRadius: "50%",
          };

          return box.animate(
            [
              { transform: "none" },
              { ...circle, transform: "scale(1.3)", offset: 0.15, easing: "ease-in" },
              { ...circle, transform: `translate(${dx}px, ${dy}px)` },
            ],
            {
              duration: 700 + Math.random() * 600,
              delay: Math.random() * 1200,
              fill: "forwards",
            },
          );
        });

        await Promise.all(animations.map((animation) => animation.finished));
        grid.style.visibility = "hidden";
        animations.forEach((animation) => animation.cancel());
        document.documentElement.style.overflow = "";
      }

      for (let i = 0; i < COLS * ROWS; i++) {
        const box = document.createElement("div");
        box.className = "box";

        box.addEventListener("mouseenter", () => {
          clearTimeout(timers.get(box));
          box.classList.add("checked");
          if (box === redBox) post(`/hover/${i}`);
        });
        box.addEventListener("mouseleave", () => {
          clearTimeout(timers.get(box));
          timers.set(
            box,
            setTimeout(() => {
              box.classList.remove("checked");
            }, UNCHECK_DELAY),
          );
        });

        boxes.push(box);
        grid.append(box);
      }

      post("/start");
    </script>
  </body>
</html>"##;
