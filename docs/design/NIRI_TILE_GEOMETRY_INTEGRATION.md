# Niri Tile Geometry Integration Plan

Status: design prepared; no niri patch is implemented yet.

Pinned upstream: niri `v26.04`, commit
`8ed0da44d974c32c6877d2f4630c314da0717ecb`.

This document records the source-level integration points found in that exact
revision. It is intentionally not a patch or a claim of runtime support.

## Geometry contract

For a normal or maximized SSD window, with client geometry (W × H),
border (b), and titlebar height (t):

- tile/frame size: ((W + 2b) × (H + t + 2b));
- client visual-geometry origin inside the tile: ((b, b + t));
- client geometry remains (W × H);
- fullscreen: frame and client geometry coincide, with no chrome.

The current prototype metrics are (b=1) and (t=40) logical units.
The geometry crate remains authoritative for pure rectangle calculations;
the compositor adapter must convert to Smithay's typed geometry and apply
physical-pixel rounding consistently.

## Confirmed niri integration points

### Tile sizing and client offset

In `src/layout/tile.rs`:

- `effective_border_width()` currently returns a border only for normal
  windows. It cannot alone represent Göll SSD because maximized windows must
  retain the titlebar while fullscreen must not.
- `tile_size()` and `tile_expected_or_current_size()` currently add only
  symmetric border width. Both need the titlebar's vertical extent for SSD.
- `window_loc()` currently centers the client in the tile. For Göll SSD the
  target offset is ((b, b+t)), not centered. The existing resize/fullscreen
  animation path must interpolate offsets without shifting the client abruptly.
- `buf_loc()` already composes `window_loc()` and the client buffer offset.
  Keeping that composition preserves CSD buffer offsets within the client geometry.
- `ipc_layout_template()` reports `tile_size`, `window_size`, and
  `window_offset_in_tile`; it must report the new frame and client offset.

### Size constraints and requests

Also in `src/layout/tile.rs`:

- `request_tile_size()` currently removes symmetric border width from both
  dimensions. It must subtract (2b) horizontally and (2b+t) vertically.
- `tile_width_for_window_width()` / `window_width_for_tile_width()` need
  horizontal border handling only.
- `tile_height_for_window_height()` / `window_height_for_tile_height()`
  need asymmetric top/bottom handling.
- `min_size_nonfullscreen()` and `max_size_nonfullscreen()` must account for
  the titlebar height without changing the client's min/max constraints.
- Maximized sizing must be checked carefully: niri requests a size for the
  client surface. The available output area must first reserve SSD geometry,
  rather than sending a frame-sized size to the client.

### Rendering

In `Tile::render_inner()`:

- The client is rendered at `location + window_loc()`; that origin becomes
  the top-left client offset below the titlebar.
- The current border rendering is separate from client rendering. The SSD
  titlebar must be drawn as compositor-owned render elements and included in
  damage tracking, clipping, opening/closing/resize animations, and snapshots.
- The existing `BorderRenderElement` can inform rounded border rendering, but
  it is not itself a titlebar, text renderer, or control renderer.
- Title text must be rendered without GTK/Libadwaita. The already-present
  text dependencies must be validated before selecting the renderer.

### Input and hit testing

- `Tile::hit()` currently distinguishes client input from generic tile
  activation only. A titlebar drag region and three control hitboxes need a
  compositor-owned hit result.
- `HitType` is defined in `src/layout/mod.rs`; it currently has only
  `Input` and `Activate`. Extending it requires auditing all exhaustive
  matches, `offset_win_pos()`, `to_activate()`, and pointer dispatch in
  `src/niri.rs`.
- Close and maximize/restore should dispatch existing window actions only
  after a confirmed control hit. Minimize must remain disabled until a Dock
  can retain and restore minimized windows.
- Dragging the titlebar should reuse the existing move-grab path, not create a
  parallel movement implementation. Resize edges remain handled by niri's
  existing resize-grab logic.
- CSD clients, dialogs/transients, XWayland and fullscreen require explicit
  policy before enabling SSD globally. Do not blindly draw Göll chrome around
  client-side decorations.

## Required implementation order

1. Introduce a compositor adapter for the pure geometry crate and tests for
   normal, maximized, fullscreen, and animated transitions.
2. Update Tile sizing, client offset, IPC layout reporting, min/max constraints,
   and size request conversion together.
3. Extend hit testing with a chrome-specific hit result and audit every
   `HitType` match before wiring pointer actions.
4. Add static compositor-rendered titlebar and controls; verify damage,
   clipping, snapshots, and animation behavior.
5. Add title text after validating a GTK-free text-rendering route.
6. Enable the policy per client class only after testing xdg-decoration,
   CSD, dialogs, XWayland, HiDPI, fullscreen and maximized behavior.

No patch should be added to `compositor/niri/patches/series` until the adapter,
Tile changes and tests compile against the pinned checkout.


## GTK-free title text rendering route

The pinned niri revision already uses Pango + Pangocairo + Cairo for compositor
UI surfaces. In particular, `src/ui/exit_confirm_dialog.rs`:

- creates a Cairo `ImageSurface`;
- builds a Pango layout through `pangocairo::functions::create_layout`;
- draws text with `pangocairo::functions::show_layout`;
- copies the Cairo image into niri's `MemoryBuffer`;
- uploads it through `TextureBuffer::from_memory_buffer` and displays it as a
  `TextureRenderElement`.

The same GTK-free pattern appears in the pinned revision's config error
notification, hotkey overlay, MRU and screenshot UI. Its `Cargo.toml`
declares `pango` and `pangocairo`, with no GTK dependency. This is a strong
existing implementation path for Göll title text; it avoids adding another
font/rendering stack or using GTK/Libadwaita.

The titlebar prototype should therefore render a cached Cairo/Pango buffer at
the output scale, then compose it with compositor-owned background and control
render elements. This still needs a focused implementation and tests for
font availability, UTF-8 titles, long-title ellipsizing, HiDPI cache invalidation,
and damage updates when the title or active state changes.


## Geometry adapter API implemented

The pure Rust crate now exposes the first tile/client adapter operations:

- `frame_size_for_client()` adds the SSD extents to a client surface size.
- `client_size_for_frame()` reverses that conversion for niri size requests.
- `client_offset()` returns the client origin inside the frame.

The conversion rules are state-aware: normal and maximized windows reserve
horizontal borders and the titlebar vertically; fullscreen maps frame and
client sizes one-to-one. The reverse conversion validates that the resulting
client dimensions remain positive and satisfy the titlebar control layout.

These are pure model APIs with unit/integration tests. They are not yet called
from niri's `Tile`; the compositor-side integration remains a subsequent
patch and must update tile sizing, configure requests, min/max constraints,
animations and IPC together.


## Additional source review: maximized sizing and animation invariants

A focused reread of the pinned `src/layout/tile.rs` confirms two important
constraints for the eventual adapter:

1. `effective_border_width()` returns `None` whenever
   `sizing_mode.is_normal()` is false. Göll must not overload that helper to
   decide whether SSD exists: maximized windows need a titlebar, while
   fullscreen windows do not. The SSD policy must be represented separately
   from niri's existing focus/border visibility.
2. `request_maximized()` forwards its supplied size directly to
   `window.request_size()` with `SizingMode::Maximized`. Therefore its input
   is a client configure size, not a frame size. The output's available
   geometry must be reduced by the SSD extents before calling it.
3. `window_loc()` currently centers the client in the tile. A fixed Göll
   offset cannot simply replace that expression during transitions: niri
   interpolates window and tile sizes through resize snapshots. The adapter
   needs an offset interpolation that reaches (border, border + titlebar)
   for normal/maximized SSD and (0, 0) for fullscreen, with the existing
   physical-pixel rounding applied after interpolation.
4. `tile_size()`, `tile_expected_or_current_size()`,
   `request_tile_size()`, width/height conversion helpers, and nonfullscreen
   min/max constraints are a coupled set. A patch changing only one or two
   methods would make floating resize, layout allocation, and Wayland
   configure sizes disagree.

The initial patch should therefore introduce an explicit, independent SSD
metrics/policy value on `Tile`, then update the full sizing conversion set
together. Reusing the existing focus-ring/border visibility as the SSD
enablement flag is not acceptable because those concepts have different
lifecycles and sizing-mode behavior.

This review is source analysis only. No niri source file has been patched yet.


## Animated client-origin adapter implemented

The pure geometry crate now exposes:

- `client_offset_for_state(metrics, state)`: normal and maximized windows
  reserve the SSD origin `(border, border + titlebar)`; fullscreen uses
  `(0, 0)`.
- `interpolate_client_offset(from, to, progress, scale)`: interpolates
  between the two origins and rounds the resulting logical position once to
  the output's physical-pixel grid. Invalid progress and scales are rejected.

This models the discontinuity that the compositor integration must handle
when entering or leaving fullscreen. It does not yet replace niri's
`Tile::window_loc()`: the compositor must feed it the actual transition
progress and preserve niri's existing resize animation semantics. The new
tests cover both endpoints, intermediate values, maximized SSD retention,
fullscreen removal, and HiDPI rounding.


## Client/frame size-constraint adapter

The geometry crate now models minimum and optional maximum dimensions as
`SizeConstraints`. It provides conversions in both directions:

- `frame_constraints_for_client()` adds SSD extents to finite minimum and
  maximum client sizes before layout allocation.
- `client_constraints_for_frame()` removes those extents when converting
  frame constraints back to client configure constraints.
- An absent maximum remains absent (unbounded); it is never represented by
  an invented large finite number.
- Fullscreen conversions preserve dimensions exactly.

Tests cover normal and maximized round-trips, finite and unbounded maxima,
and fullscreen invariance. These helpers are still independent of niri's
`Tile`; wiring them into niri requires changing the coupled sizing methods
together and validating all their layout callers.


### Mapping niri's size hints

The adapter uses `Option<Size>` for maximum constraints. When wiring it into
niri, translate each non-positive/unbounded maximum dimension according to the
pinned `LayoutElement::max_size()` contract; do not blindly add SSD extents to
the numeric zero sentinel. Preserve the unbounded state as `None`, convert
finite axes independently, and map back only at the niri boundary.

The existing `Tile::window_loc()` centers the client in the frame. With Göll
SSD, the target origin is asymmetric: `(border_width, border_width +
titlebar_height)`. It must be replaced as a single animated origin calculation,
not by adjusting only the vertical center. Its consumers include buffer
positioning, input-region hit testing, floating/scrolling layout hit testing,
move-grab pointer offsets, and IPC's `window_offset_in_tile`. All must continue
to agree on one client origin.

The first compositor patch must update all these consumers together; changing
the origin in one call site would silently desynchronize pointer and rendering
coordinates. A local WSL2 build harness is now available, and the unmodified
pinned niri package passes `cargo check --locked -p niri`.


## Source audit: size-hint and pointer-coordinate contracts

The pinned revision's `LayoutElement::max_size()` returns Wayland's
`max_size` dimensions after applying window rules. The layout helpers treat a
non-positive maximum dimension as unbounded (the `ensure_min_max_size_maybe_zero`
contract), and niri's floating and workspace allocation paths consume those
values directly. The Tile adapter must therefore convert width and height
independently: add SSD extents only to positive finite maxima, and preserve
zero/unbounded axes unchanged. Minimum dimensions remain finite and receive
the corresponding frame extents.

The client origin is not merely a rendering detail. The pinned source uses
`window_loc()` in at least these paths:

- `Tile::buf_loc()` and `Tile::is_in_input_region()`;
- `Tile::ipc_layout_template()` (`window_offset_in_tile`);
- `InteractiveMoveData::tile_render_location()`, which preserves the
  pointer's relative position inside the client while moving a tile;
- floating popup target geometry;
- workspace and scrolling hit testing through `Tile::hit()` and
  `HitType::hit_tile()`.

Consequently, the compositor must expose one authoritative animated client
origin and keep all these consumers on it. A separate render-only titlebar
offset is not safe. Chrome hit targets must be resolved before generic tile
activation, while client input must continue to use the client-relative
coordinates produced by that same origin.

The pinned `Tile::hit()` currently returns only client `Input` or generic
tile `Activate`. The current `HitType` also flows through exhaustive pointer
dispatch in `src/niri.rs`; adding close, maximize, and titlebar-drag targets
requires tracing those dispatch sites and all `HitType` transformations,
not just extending the enum. Minimize remains unavailable until Göll has a
Dock/state-restoration contract.

This additional audit is source inspection against the pinned commit. The
unmodified upstream package now compiles locally with `cargo check --locked
-p niri`; the same baseline check is being added to CI. This does not establish
Göll-integrated compilation, runtime rendering, or pointer interaction.

## Constraint-adapter regression fixes

The pure geometry adapter now mirrors niri's per-axis maximum-size convention:

- A missing maximum means both axes are unbounded.
- Within a present maximum size, each non-positive axis remains independently
  unbounded; SSD extents are added only to positive finite axes.
- The inverse conversion preserves those sentinel axes without subtracting
  decoration extents from them.
- Min/max conversion no longer applies titlebar hitbox-width validation to
  client size hints. Presentation geometry and layout constraints are separate:
  narrow client minimums remain valid constraints and must not prevent a window
  from being sized or mapped.

Regression coverage exercises zero and negative unbounded sentinels, mixed
bounded/unbounded axes, round-trip conversion, and small minimum client sizes.
The local crate suite passes 23 tests. These fixes are still in the standalone
geometry adapter; they have not yet been wired into niri's Tile.

## SSD eligibility and independent chrome metrics

The pinned `LayoutElement::has_ssd()` contract is based on the committed
xdg-decoration mode (ServerSide), with a KDE server-decoration fallback when
xdg-decoration is absent. It is therefore a useful compatibility gate for the
first Göll SSD prototype: do not draw Göll chrome around clients that explicitly
selected client-side decorations.

This protocol state is not itself a Göll decoration implementation. The
compositor must still render the titlebar, controls and frame. Likewise,
`effective_border_width()` is tied to niri's existing normal-mode border and
must not be reused as the Göll chrome enablement or metrics source. Göll's
titlebar height and frame border are independent of focus-ring visibility and
must remain present for maximized SSD windows while disappearing for
fullscreen.

The pinned `Tile::has_ssd()` behavior was verified in
`src/window/mapped.rs`: ServerSide is true, ClientSide is false, and the
KDE decoration state is consulted only when xdg-decoration mode is absent.
The first implementation should preserve this compatibility boundary and
keep the existing focus ring as a separate visual layer.

## Resize-animation snapshot contract

The pinned `Tile::update_window()` captures both client size and tile size
when replacing an in-flight resize animation. It reconstructs the previous tile
size from the previous `SizingMode` and border configuration before creating
the next animation. Göll SSD extents must participate in that reconstruction
as well as in `tile_size()` and `tile_expected_or_current_size()`; otherwise
an interrupted transition will jump or animate from the wrong frame size.

The existing `ResizeAnimation::fullscreen_progress` tracks the transition
between fullscreen and non-fullscreen independently of the maximized/normal
expanded state. That is the appropriate progress source for interpolating the
client origin between (0, 0) and the decorated origin. The existing
`expanded_progress` cannot drive Göll chrome visibility because maximized
windows are expanded in niri's current border model but must retain Göll's
titlebar.

This makes the initial Tile patch scope explicit: stable and expected frame
sizes, previous-frame reconstruction, client-origin interpolation, size
requests, min/max hints, and IPC must be updated together. Rendering and hit
testing follow only after this geometry contract compiles and passes tests.
