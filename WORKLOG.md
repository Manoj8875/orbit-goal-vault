# Work log (honest build timeline)

Stellar Hacks: Full Orbit — submissions open 14 Dec 2026, close 30 Dec 2026
01:30 IST. Only work done during the hackathon is scored, so this log and
the dated git commits record when everything was built.

- 2026-12-12: Project approved. Installed Rust (rustup, minimal) +
  stellar-cli 30.0.1 under ~/workspace/tools. Wrote Soroban goal-vault
  contract (create_goal / deposit / withdraw / get_goal / progress_bps,
  streak tracking) with unit tests, and the static web UI.
- 2026-12-12: Unit tests 5/5 pass. Built wasm (8,718 bytes) with
  stellar-cli 30.0.1, deployed to testnet:
  CBP6YBVO7BM7WHR7564Z6PZHJTSN3CT7XLNXTSGYBE3QEKNGHVPB35H3
  (deploy tx 65d16059…b2db64e). Live demo flow: created goal #1
  "New phone" 50 XLM/30d (tx b53ed8ed…e14711), deposited 20 XLM
  (tx 5e0472cf…f943e9), progress 40%, streak 1; early withdraw rejected
  with Locked error #5. Web UI wired to the contract (SDK vendored
  locally so the page is self-contained); screenshot added.
- 2026-12-12: Demo video recorded against the live UI + testnet contract
  (goal #2: create dbb5c74f…, deposit 20 XLM 4d9ec98b…, deposit 30 XLM
  5dc9ad33…, withdraw 50 XLM 3fdb597c…), 41s with subtitles. Repo
  published to GitHub (Manoj8875/orbit-goal-vault) with root redirect for
  GitHub Pages. Remaining: DoraHacks submission (opens 14 Dec 21:30 IST,
  closes 30 Dec 01:30 IST).
