# EQ (macos-parametric-eq)

System-wide parametric EQ for macOS in Rust (egui/eframe, objc2 Core Audio bindings).

## Commands
- `cargo clippy --all-targets -- -D warnings` and `cargo test`: what CI runs. CI starts no audio.
- `cargo test aggregate -- --ignored`: builds real aggregates on the built-in speakers and mic
  (needs audio capture permission; plays nothing, leaves the default output alone).
- `./scripts/bundle.sh`: universal signed `target/EQ.app`. Run the app from the bundle, not
  `cargo run`, or macOS won't grant system-audio capture to the app.
- `eq --status` (read-only report, ask bug reporters for it), `eq --headless 10` (prints levels).

## Audio pipeline (src/audio)
- Process tap on the default output (`tap.rs`, muted while read) + private aggregate of the
  output device and the tap (`aggregate.rs`); one IOProc reads the tap, writes the hardware.
- Core Audio does not nest aggregates: an aggregate inside ours has no output streams, so the
  tap mutes everything and nothing plays (issue #4). When the output is itself an aggregate
  (Audio MIDI Setup aggregate or Multi-Output Device), its composition (sub-devices, main,
  clock, stacked) is copied into ours instead. `Engine::start` refuses to run if our
  aggregate's output streams differ from the output's, rather than muting the system.

## Gotchas
- After a dependency change run `python3 scripts/notices.py` and commit `THIRD-PARTY-NOTICES.txt`
  (it ships in EQ.app; CI checks it). Dependabot PRs fail CI until this is done.
- Before publishing a claim about another app on the site, read its CHANGELOG at the latest tag, not only
  the README and code: the SystemEQ table was wrong once.
- Edit `bundle/Info.plist` by hand or with sed: PlistBuddy rewrites the whole file's formatting.
- Leave the guide pages' "Applies to EQ x.y" stamps alone on a release; change one only when
  that page's content is reviewed against the new version.
- objc2's debug message-send type check panics on `isEqual:` against Swift-backed NSStrings
  (BOOL encoding 'B' vs 'c'); compare `description` text in tests instead.
