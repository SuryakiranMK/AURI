# AURI Monthly Recap & Yearly Wrap — Implementation Plan (Option 2: Monthly Rollup Architecture)

> **Status:** Planned for future implementation  
> **Architecture Choice:** Option 2 — Compact `MonthlyWrap` Rollup Buckets in `Saved`  
> **Design Language:** AURI Obsidian Glass · Theme Accent · Blurred Cover Backdrop

---

## 1. Overview & Goals

Bring Spotify Wrapped / Metrolist-style **Monthly Recaps** (e.g., *November 2026*) and **Yearly Wraps** (e.g., *2026 Wrap*) directly into AURI—running **100% locally and privately** for signed-in, signed-out, and local/cached playback—without sacrificing AURI's instant startup or low memory footprint in Gaming Mode.

### Key Objectives
1. Replace cumulative all-time-only stat counters with **month-indexed rollups (`YYYYMM`)** inside `Saved`.
2. Fix the existing `StatsPeriod` filters (`7 days`, `30 days`, `12 months`, `All time`) and `Busiest day / hour` calculations in [`src/ui.rs`](src/ui.rs) so every metric reflects real filtered data.
3. Introduce a **Monthly & Yearly Wrap** experience directly inside the **Stats** view:
   - **Bento Summary View** (instant overview + 12-Month Evolution Strip).
   - **Interactive Story Deck** (focused full-stage experience with live `#1` soundtrack playback and keyboard/click slide navigation).
   - **Shareable AURI Poster Card** (export PNG / copy to clipboard) & **1-click Save Top Tracks as Playlist**.

---

## 2. Data Model (`src/app.rs`)

### 2.1 Monthly Rollup Structures
Add compact, serde-defaulted rollup structs indexed by `month_key: u32` (format `YYYYMM`, e.g., `202612`):

```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MonthlyWrap {
    pub month_key: u32,                 // YYYYMM, e.g. 202612
    pub listen_ms: u64,
    pub plays: u32,
    pub active_days: Vec<u32>,          // sorted day_keys (unix_secs / 86400)
    pub hourly_ms: [u32; 24],
    pub tracks: Vec<TrackStat>,         // capped cleanly (e.g. top 250 per month)
    pub artists: Vec<ArtistStat>,       // capped cleanly (e.g. top 100 per month)
    pub albums: Vec<AlbumStat>,         // capped cleanly (e.g. top 75 per month)
}
```

Add to `Saved`:
```rust
#[serde(default)]
pub monthly_wraps: Vec<MonthlyWrap>,
```

### 2.2 Storage Size & Performance Analysis
- A typical active month contains ~100–250 unique tracks and ~30–80 artists (~25–45 KB serialized JSON per month).
- Over 12 months, total JSON size remains ~350–500 KB, preserving AURI's sub-second load and tiny RAM footprint.
- Yearly Wrap (`2026`) requires **zero extra persisted tables**—it dynamically aggregates all `MonthlyWrap` entries where `month_key / 100 == year`.

### 2.3 Play Threshold & Accurate Recording Rules
- **Play Qualification Rule (Anti-Skip Protection)**:
  - Track starts should **not** immediately count as a "play" if skipped within seconds.
  - Maintain an ephemeral `pending_play_track: Option<(String, u64)>` (`video_id`, accumulated `listen_ms`) inside `App` (not persisted).
  - Once `accumulated_listen_ms >= 15_000` (15 seconds) **or** the track finishes cleanly (for short songs `< 15s`), commit `+1 play` to:
    - `DailyActivity`
    - Active `MonthlyWrap` (`month_key` from local civil year/month)
    - All-time `stats_top_*` rollups
  - Continuous `listen_ms` ticks (`delta < 2000ms` when `!paused && history_enabled`) increment both `DailyActivity` and the active `MonthlyWrap` (`tracks`, `artists`, `albums`, `hourly_ms`, `listen_ms`).
- **Privacy Gate**:
  - Respect `Saved::history_enabled` everywhere (`record_stat_play`, `MonthlyWrap`, and `listen_ms` tick accumulator).
- **Backward Compatibility / Startup Seeding**:
  - Keep existing `stats_daily`, `stats_top_tracks`, `stats_top_artists`, and `stats_top_albums` intact so historical totals before upgrading remain visible under `"All time"`.
  - Optionally seed the current month's `MonthlyWrap` on first load if `monthly_wraps.is_empty() && !stats_daily.is_empty()`.

### 2.4 Real Stats Filtering & Derived Aggregation Helpers
Create a pure aggregation helper `compute_wrap_summary(saved: &Saved, scope: WrapScope) -> WrapSummary`:
- `WrapScope`:
  - `Period(StatsPeriod)` (`SevenDays`, `ThirtyDays`, `TwelveMonths`, `AllTime`)
  - `Month(u32)` (`YYYYMM`)
  - `Year(u32)` (`YYYY`)
- Computes:
  - `total_listen_ms`, `total_plays`, `unique_songs`, `unique_artists`
  - `longest_streak_days`, `current_streak_days`
  - `busiest_day_of_week` (Monday–Sunday) & `busiest_hour` (replacing the existing static placeholders in [`src/ui.rs`](src/ui.rs))
  - `top_tracks`, `top_artists`, `top_albums` sorted by `listen_ms` (falling back to `plays`)
  - `monthly_peaks: Vec<MonthlyPeak>` *(for Year scope: top track/artist/cover + minutes per month `Jan..Dec`)*
  - `discovery_stats`: count of tracks/artists appearing in the chosen period that were not present in earlier `MonthlyWrap`s (`New discoveries` vs `Comfort replays %`).

---

## 3. UI & Aesthetic Design (`src/ui.rs`)

All UI stays strictly within **AURI's existing visual system**: Theme Base (`Obsidian` / `Pure OLED`), translucent card panels (`veil(0.04)` fill + `veil(0.08)` 1px border), active `theme_palette` accent, blurred `#1` cover art ambient wash, and existing display/medium typography.

### 3.1 Entry Points (No Sidebar Clutter)
- **Inside `Stats` Page**:
  - Add a compact **Recap / Wrap** pill switcher at the top right alongside time filters:
    - `Overview` (existing Stats dashboard, now powered by real filtered data)
    - `Monthly Recap` (month selector dropdown/pills, e.g. `Dec 2026`, `Nov 2026`)
    - `Yearly Wrap` (year selector, e.g. `2026`)
  - Add a subtle **"Your [Month] Recap is ready"** highlight card inside `Stats` when a completed month/year has recorded plays.
- **Launch Interactive Wrap Button**:
  - Prominent accent pill: **`▶ Play Interactive Wrap`**.

### 3.2 Bento Summary View (Default Recap Mode)
- **Hero Summary Strip**:
  - Ambient blurred cover of `#1 Track` / `#1 Artist` behind a dark obsidian glass card.
  - Giant readout (`XX h YY m` listened), total plays, unique artists, active days count, and Listener Archetype badge (*Night Owl*, *Morning Listener*, etc.).
  - Action pills: **`▶ Play Interactive Wrap`** and **`Save Top 25 as Playlist`** (triggers `Action::PromptCreatePlaylistWithSongs`).
- **Top #1 Track & Top #1 Artist Highlight Pair**:
  - Left card: `#1 Anthem` with large square cover, play count, hours played, and 1-click play.
  - Right card: `#1 Artist` with rotating circular disc (`rotating_circular_artwork`), % share of total listening time, and favorite song by them.
- **Top 5 Tracks · Top 5 Artists · Top Albums Grid**:
  - Reuses AURI's clean row/progress-bar aesthetic with direct hover play.
- **12-Month Evolution Strip** *(Yearly Wrap mode)*:
  - Clean horizontal 12-column timeline (`Jan` → `Dec`) where each column displays a mini bar proportional to monthly listening minutes, the month's `#1` artist/song cover thumbnail, and hover tooltip (*"July · 18h 40m · Top: Artist Name"*).

### 3.3 Interactive Story Deck (`Route` or Full-Stage Overlay Mode)
Opens inside a focused full-stage view (similar to `now_playing`):
- **Controls**: Previous / Next slide arrows, dot progress indicator at top, `←` / `→` / `Esc` keyboard shortcuts, audio mute/pause toggle, and **`Exit`** button.
- **Live Soundtrack**: Automatically plays (or crossfades into) the user's `#1` track (or updates audio preview per slide when navigating `#5 → #1` countdowns).
- **6 AURI Slides**:
  1. **The Pulse**: Total hours, plays, active days, longest streak, real busiest day & hour, and listener daypart personality.
  2. **The Obsession (#1 Song)**: Giant blurred cover stage, track title, total minutes & play count on that track alone.
  3. **Top 5 Anthems**: Staggered animated dark-glass rows with instant play-on-click + `Save as Playlist`.
  4. **Top Artists**: Spinning circular artwork + `#1` share percentage + runner-up accent bars.
  5. **Taste & Discovery**: New artists/tracks discovered vs. comfort replay ratio + 12-Month Evolution snapshot *(in Yearly mode)*.
  6. **AURI Wrap Poster Card**: Compact bento poster combining `#1` cover mosaic, Top 5 Artists, Top 5 Songs, total time, and theme accent — with **`Copy Card`** (render offscreen `ColorImage` -> system clipboard via `arboard`) and **`Save PNG`** buttons.

---

## 4. Verification & Testing Plan

1. **Unit Tests (`src/app.rs` & `src/ui.rs`)**:
   - `MonthlyWrap` creation, `month_key` routing (`YYYYMM`), and per-month capping.
   - 15-second qualification threshold preventing rapid track skips from inflating play counts.
   - Respecting `history_enabled = false` across both plays and `listen_ms` ticks.
   - `YearlyWrap` aggregation across multiple `MonthlyWrap` buckets + `Discovery vs Comfort` math + streak/busiest-day derivation.
   - Serialization round-trip on legacy `Saved` JSON with missing `monthly_wraps` field (`#[serde(default)]`).
2. **UI & Export Verification**:
   - `cargo test` passes with zero regressions.
   - Poster export produces valid PNG bytes with `image` crate and copies RGBA image cleanly via `arboard`.

---

## 5. Rollout Sequence

1. **Phase 1 — Data Engine**: Add `MonthlyWrap`, `Action` updates, 15s play qualification, real `StatsPeriod` filtering, and real busiest day/hour math.
2. **Phase 2 — Monthly & Yearly Bento UI**: Add `Monthly Recap` & `Yearly Wrap` views inside `Stats`, `12-Month Evolution Strip`, and `Save as Playlist`.
3. **Phase 3 — Interactive Story Deck & Poster Export**: Implement full-stage slide viewer, live soundtrack switching, and PNG/Clipboard poster export.
