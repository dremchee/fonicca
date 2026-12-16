# Changelog

## [0.1.9] - 2026-12-16

- Move internal documentation out of docs (6ec1c7e)
- Publish bilingual Fonicca documentation with VitePress (ab54a69)
- Use the Fonicca icon on the documentation site (975e83a)
- Document Fonicca features in separate bilingual guides (0a46e7b)
- Clip the light corners of the documentation screenshot (ceb4174)
- Link localized documentation from the Help menu (08b2c8c)
- Drag tracks and folders into Fonicca to add them to the library (226ee3b)

## [0.1.8] - 2026-11-27

- Pilot UI SDK in the musical key filter (9cd58d0)
- Migrate core controls to UI SDK and add category icons (211fae9)
- Complete the UI SDK migration and polish the mini player (60605bb)

## [0.1.7] - 2026-11-27

- Pin the Rust toolchain for desktop builds (fa8aec7)
- Add audio export formats and stem format selection (f25b305)
- Enable dragging across the library title bar (ad1eb7a)
- Move library playback into a floating mini player (204d08c)
- Consolidate mini-player state and track navigation (a545713)
- Simplify stem staging and audio format resolution (54d94f8)
- Refresh Fonicca screenshots in the Tape theme (f0e1a8b)
- Make Tape the default theme and update app icons (34678d5)
- Smooth mini-player transitions on pause and stop (0ffb048)
- Add a Fonicca user guide (2e09d48)

## [0.1.6] - 2026-11-06

- Filter by tag and remove tags from individual samples (6a2c394)
- Add audition progress and fade the spectrum on pause (f2e0c48)
- Move column controls into full-width table headers (95f014d)
- Add library breadcrumbs and compact filter-row search (29689ca)
- Refine filter reset, key mode selection and field focus (b97b544)
- Refine column resizing and fit widths to the viewport (090f5a8)

## [0.1.5] - 2026-11-04

- Add collapsible sidebar and animated pinned playback row (e3af920)
- Optimize grouped library pagination with deferred metadata loading (1dce8fc)
- Harden editor session transfers and cache history diagnostics (202d66a)
- Extract sample rows and loaded-track pinning from the virtual list (b65b358)
- Reuse waveform cache at the capped viewport resolution (0b2c4e9)
- Align minimap handles and refine meter and column controls (f57b0fd)
- Document optimization measurements and final regression checks (ed8b862)
- Bound row waveform invalidation state and reject stale cache responses (12af99b)
- Keep the latest playback request authoritative through source preparation (c81195e)
- Record row cache and playback transition audits (b6692e2)
- Cancel obsolete spectrogram analysis when editor ownership changes (23872b8)
- Add isolated packaged resource profiling and platform smoke workflow (ae3f62f)
- Record verified native lifecycle measurements and harden evidence audit (7f321f4)
- Expose smoke build progress and cache trusted PR dependencies (970c63e)
- Capture AppImage media diagnostics and retain failed smoke caches (6094be9)
- Bundle AppImage media dependencies and isolate plugin diagnostics (82d3ba0)
- Install GStreamer packaging tools for Linux releases (7dca58a)
- Include packaging configuration in resource audit provenance (6bdcc9d)
- Use the production WebKit context in Linux lifecycle smoke (ff140a2)
- Extract editor session lifecycle behind the existing store API (1800b56)
- Separate editor saving and region export commands (47cffc1)
- Extract editor playback generations and polling with lifecycle verification (d6b0f44)
- Replace key dropdown with piano-style note picker (7becd89)
- Manage sample columns with TanStack Table (209847a)
- Add inline tag assignment and overflow fading (1caa604)
- Update editor playback bounds without restarting audio (318997e)
- Refine minimap range frame and resize handles (42b663f)
- Animate sidebar while keeping its toggle in place (6a206ae)
- Animate inline stem groups without reloading the list (7cce2cc)
- Fix collapsed sidebar toggle and header positioning (d041b38)
- Add centered audition player with track details and reactive lighting (4b4b55c)
- Expand header search from a compact search button (7e62806)

## [0.1.4] - 2026-10-30

- Measure editor operation latency and add reproducible audio benchmarks (2034b0e)
- Extract editor waveform request lifecycle with stale-session protection (a3fdebc)
- Separate editor toolbar, pointer gestures and keyboard commands (072617e)
- Speed up block effects and contiguous normalization scans (3fd4d89)
- Separate editor canvas painting from view lifecycle (cf38561)
- Bound library page retention and separate navigation and selection (221ef63)
- Speed up library ordering and fetch selection IDs by range (529fb10)
- Share background job polling, command state and model storage reads (9291952)
- Generate UI and native model metadata from one catalog (6457fc6)
- Reduce library scroll rendering cost with shared cell tooltips (67b93dc)
- Move editor processing copies and gain rendering outside session locks (ba2ac2e)
- Prepare pastes on workers and share immutable clipboard samples (e9daaa1)
- Prepare transcription from shared editor blocks outside session locks (94f470f)
- Save immutable editor versions on workers with guarded session commits (4b9ebc1)
- Run slice detection and export on workers and discard stale previews (b27faf8)
- Verify public model graph integrity before release packaging (67d8d8f)
- Load editor and settings UI on demand and measure production bundles (0ebf821)
- Document current architecture dependencies and refactoring evidence (8f073f2)
- Verify final native workloads and audit refactoring completion (6e8c893)
- Complete isolated foreground WebView and native editor measurements (8d573cd)
- Remove unused UI components and obsolete icon concepts (407add7)
- Add WAV MP3 and Ogg export with sample rate conversion (fbc60ce)
- Detach the live editor session into a separate window (7bce042)
- Resize saved loop boundaries with live playback and undo (af81725)
- Reset playback and discard stale editor sessions after UI reload (6ab9f92)
- feat(editor): add loop flags, labels and direct marker dragging (2091355)
- fix(editor): connect marker stems to flags and remove loop shading (9f1722f)
- fix(editor): preserve waveform cache for marker and loop edits (3408197)
- feat(editor): refine badges, toolbar menus and autoplay controls (80ba9b3)
- refactor(settings): remove obsolete preview waveform controls (ae5c746)

## [0.1.3] - 2026-10-29

- Format updater release notes as readable sections and lists (8aaf849)
- Fit tooltip width to centered text lines (bf38130)
- Prevent popover autofocus from opening tooltips on mouse clicks (f7f42ce)
- Add configurable row playback and align stem rows (06ea593)
- Share disk-backed editor audio and reuse waveform caches (11ed86b)
- Add draggable performance monitor and sidebar model download (edaef92)
- Document editor optimizations and defer the sound map design (a4f1577)
- Align editor canvases and timeline drawing to device pixels (c08b336)
- Add minimal waveform overview resize handles (2e23d1b)
- Limit bounded decoder helper to test builds (9b79d33)
- Refine waveform overview controls and marker region saving (b0cd2df)
- Add native two-track vocal and instrumental separation (484f73a)
- Show model downloads as compact sidebar badges (97880f9)
- Download vocal model graphs instead of embedding them (a96fab4)
- Document external model graph distribution and publishing (458b544)
- Add patch release command with automatic push (c1c8f63)

## [0.1.2] - 2026-10-28

- Sign macOS app bundles and verify release signatures (648fc4f)
- Add release command for version bumps and changelog generation (00d34b8)

