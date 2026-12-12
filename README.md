# 🛰️ Orbit Goal Vault

**Save on Stellar. Locked until you reach it.**

A savings-goal vault built for **Stellar Hacks: Full Orbit**. You create a
goal (name, target, deadline) and deposit XLM into a Soroban smart
contract. The contract is a true lock: funds can only be withdrawn when
the target is reached **or** the deadline passes. There is deliberately no
early-withdrawal path — that discipline is the product. A daily deposit
streak rewards consistency, and the web UI shows progress and a finish-date
projection.

Goal-based saving is how crores of people in India already save (chits,
gullaks, RDs). Stellar's cheap, fast rails make the same habit programmable
— and the lock makes it stick.

**Live demo:** https://manoj8875.github.io/orbit-goal-vault/ (Stellar testnet, free friendbot XLM, no real funds)

**Demo video:** 41-second walkthrough recorded against the live testnet contract (create goal -> deposit -> early withdraw rejected -> goal reached -> withdraw), submitted with the hackathon entry.

## Live on Stellar testnet (verify it yourself)

| What | Value |
|---|---|
| Contract ID | `CBP6YBVO7BM7WHR7564Z6PZHJTSN3CT7XLNXTSGYBE3QEKNGHVPB35H3` |
| Token | Native XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` |
| Deploy tx | [`65d16059…b2db64e`](https://stellar.expert/explorer/testnet/tx/65d16059518f67d443ac0fb75d0dd174e033c464b5912efb0a36d3519b2db64e) |
| Create goal #1 tx ("New phone", 50 XLM, 30 days) | [`b53ed8ed…e14711`](https://stellar.expert/explorer/testnet/tx/b53ed8edd26f940353b27fbe09858dd728cd4d5b90160e9ae82dced975e14711) |
| Deposit 20 XLM tx | [`5e0472cf…f943e9`](https://stellar.expert/explorer/testnet/tx/5e0472cfcb562721842a117ee78e12b0f7250e1211728b629deeda0467f943e9) |
| Early withdraw attempt | Rejected on-chain: `Error(Contract, #5)` = `Locked` |
| Demo-video flow, goal #2 create | [`dbb5c74f…7556f6e`](https://stellar.expert/explorer/testnet/tx/dbb5c74fddcd236f251914f86a84e031d6e25c6b847eb75f8e4b5a0387556f6e) |
| Demo-video deposit 20 XLM | [`4d9ec98b…90a41`](https://stellar.expert/explorer/testnet/tx/4d9ec98b7bc43e90c6eb03c79595fadec8d9030555a6bd6c30f1923ac6b90a41) |
| Demo-video deposit 30 XLM (goal reached) | [`5dc9ad33…0daae`](https://stellar.expert/explorer/testnet/tx/5dc9ad333784cccda999415935a8f94ff2f5ce2390cc9fb83e2d055460c0daae) |
| Demo-video withdraw 50 XLM | [`3fdb597c…68557`](https://stellar.expert/explorer/testnet/tx/3fdb597c912ee28e0606d751d01833692dea94a7b2353ee3e2541c8d75a68557) |

After the deposit, `get_goal(1)` returns `saved: 200000000` (20 XLM),
`progress_bps(1)` returns `4000` (40%), `streak_days: 1`.

## How it works

Contract (`contracts/goal-vault/src/lib.rs`, soroban-sdk 30):

- `create_goal(owner, name, target, deadline) -> id`
- `deposit(from, goal_id, amount)` — anyone may top up a goal; only the
  owner can withdraw. Updates the consecutive-day streak.
- `withdraw(goal_id)` — owner only; succeeds only if `saved >= target`
  or `now >= deadline`, otherwise `Locked` error.
- `get_goal(id)`, `goal_count()`, `progress_bps(id)`, `token()`

Web UI (`web/index.html`, single static file, mobile-first): creates a
testnet demo wallet in the browser, funds it via friendbot, and calls the
contract through Soroban RPC with `@stellar/stellar-sdk` — create goal,
deposit, progress bar, streak, projection, withdraw when unlocked.

## How to run

### Web UI
Serve the `web/` folder with any static server and open it:

```sh
cd web && python3 -m http.server 8000
# open http://localhost:8000
```

Click "Get free testnet XLM", create a goal, deposit. Everything runs
against Stellar testnet; no real funds, no API keys.

### Contract tests
Requires Rust (stable) + `wasm32v1-none` target:

```sh
rustup target add wasm32v1-none
cargo test
```

5 tests cover: create + deposit + progress, lock until target, unlock
after deadline below target, streak counting, validation errors.

### Build & deploy your own
Requires [stellar-cli](https://developers.stellar.org/docs/tools/cli) v30+:

```sh
stellar contract build
stellar keys generate my-key --network testnet --fund
stellar contract deploy \
  --wasm target/wasm32v1-none/release/goal_vault.wasm \
  --source my-key --network testnet \
  -- --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
```

Then set `CONTRACT_ID` at the top of `web/index.html` to your contract.

## Honest limitations

- Testnet only; demo wallet key lives in browser localStorage — fine for a
  testnet demo, never for real funds.
- The lock is absolute until goal/deadline (by design); pick deadlines
  you can live with.
- One token per deployment (native XLM here); USDC would be a constructor
  argument change.
- Built during the hackathon window; see `WORKLOG.md` for the dated
  timeline.

## License

MIT
