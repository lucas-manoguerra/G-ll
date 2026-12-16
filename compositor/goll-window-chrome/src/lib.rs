//! Pure logical geometry for Göll server-side window decorations.
//!
//! This crate deliberately has no compositor, Wayland, rendering, or toolkit
//! dependencies. Coordinates and metrics are expressed in logical units.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains(self, point: Point) -> bool {
        point.x >= self.x
            && point.y >= self.y
            && point.x < self.x + self.width
            && point.y < self.y + self.height
    }

    /// Scale and round both edges, then derive the physical extent.
    /// Rounding edges once avoids accumulating width/position discrepancies.
    pub fn to_physical(self, scale: f64) -> Result<PhysicalRect, GeometryError> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(GeometryError::InvalidScale);
        }
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
            || self.width < 0.0
            || self.height < 0.0
        {
            return Err(GeometryError::InvalidRect);
        }
        let left = (self.x * scale).round();
        let top = (self.y * scale).round();
        let right = ((self.x + self.width) * scale).round();
        let bottom = ((self.y + self.height) * scale).round();
        let physical_width = right - left;
        let physical_height = bottom - top;
        let i32_min = i32::MIN as f64;
        let i32_max = i32::MAX as f64;
        let u32_max = u32::MAX as f64;

        if [left, top, right, bottom, physical_width, physical_height]
            .iter()
            .any(|value| !value.is_finite())
            || left < i32_min
            || left > i32_max
            || top < i32_min
            || top > i32_max
            || right < i32_min
            || right > i32_max
            || bottom < i32_min
            || bottom > i32_max
            || physical_width < 0.0
            || physical_width > u32_max
            || physical_height < 0.0
            || physical_height > u32_max
        {
            return Err(GeometryError::PhysicalOutOfRange);
        }

        Ok(PhysicalRect {
            x: left as i32,
            y: top as i32,
            width: physical_width as u32,
            height: physical_height as u32,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowChromeMetrics {
    pub titlebar_height: f64,
    pub corner_radius: f64,
    pub border_width: f64,
    pub control_diameter: f64,
    pub control_hit_size: f64,
    pub control_gap: f64,
    pub horizontal_padding: f64,
}

impl Default for WindowChromeMetrics {
    fn default() -> Self {
        Self {
            titlebar_height: 40.0,
            corner_radius: 12.0,
            border_width: 1.0,
            control_diameter: 12.0,
            control_hit_size: 28.0,
            control_gap: 8.0,
            horizontal_padding: 16.0,
        }
    }
}

impl WindowChromeMetrics {
    fn validate(self) -> Result<(), GeometryError> {
        let values = [
            self.titlebar_height,
            self.corner_radius,
            self.border_width,
            self.control_diameter,
            self.control_hit_size,
            self.control_gap,
            self.horizontal_padding,
        ];
        if values.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(GeometryError::InvalidMetrics);
        }
        if self.titlebar_height <= 0.0
            || self.control_hit_size <= 0.0
            || self.control_diameter > self.control_hit_size
        {
            return Err(GeometryError::InvalidMetrics);
        }
        Ok(())
    }
}

/// Minimum and optional maximum client dimensions advertised by a Wayland
/// toplevel. `None` means both axes are unbounded; within `Some(max)`, each
/// non-positive axis independently represents an unbounded maximum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SizeConstraints {
    pub min: Size,
    pub max: Option<Size>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Maximized,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControl {
    Close,
    Minimize,
    ToggleMaximize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    Control(WindowControl),
    Drag,
    Client,
    Frame,
    Outside,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowChromeGeometry {
    pub state: WindowState,
    pub frame_rect: Rect,
    pub client_rect: Rect,
    pub titlebar_rect: Option<Rect>,
    pub title_rect: Option<Rect>,
    pub control_rects: [Option<Rect>; 3],
    pub drag_rect: Option<Rect>,
    pub frame_size: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    InvalidClientSize,
    InvalidMetrics,
    InvalidScale,
    InvalidRect,
    PhysicalOutOfRange,
    GeometryOverflow,
    ClientTooNarrow,
    InvalidProgress,
}

impl fmt::Display for GeometryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for GeometryError {}

impl WindowChromeGeometry {
    /// Convert a client surface size into the outer tile/frame size.
    ///
    /// This is the size niri's layout should reserve. It must not be sent to
    /// the Wayland client as its configure size.
    pub fn frame_size_for_client(
        client_size: Size,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Size, GeometryError> {
        if !client_size.width.is_finite()
            || !client_size.height.is_finite()
            || client_size.width <= 0.0
            || client_size.height <= 0.0
        {
            return Err(GeometryError::InvalidClientSize);
        }
        if state == WindowState::Fullscreen {
            return Ok(client_size);
        }
        metrics.validate()?;
        let width = client_size.width + 2.0 * metrics.border_width;
        let height = client_size.height + metrics.titlebar_height + 2.0 * metrics.border_width;
        if !width.is_finite() || !height.is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        Ok(Size::new(width, height))
    }

    /// Convert an outer tile/frame size back into the client configure size.
    ///
    /// Normal and maximized SSD reserve borders on both horizontal sides,
    /// plus the titlebar and borders vertically. Fullscreen has no chrome.
    pub fn client_size_for_frame(
        frame_size: Size,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Size, GeometryError> {
        if !frame_size.width.is_finite()
            || !frame_size.height.is_finite()
            || frame_size.width <= 0.0
            || frame_size.height <= 0.0
        {
            return Err(GeometryError::InvalidClientSize);
        }

        if state == WindowState::Fullscreen {
            return Ok(frame_size);
        }

        metrics.validate()?;
        let width = frame_size.width - 2.0 * metrics.border_width;
        let height = frame_size.height - metrics.titlebar_height - 2.0 * metrics.border_width;
        if !width.is_finite() || !height.is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        if width <= 0.0 || height <= 0.0 {
            return Err(GeometryError::InvalidClientSize);
        }
        // Size conversion must not impose presentation hitbox constraints on
        // the client min/max hints. Narrow windows are handled by layout policy.
        Ok(Size::new(width, height))
    }

    /// Convert client min/max constraints into outer frame constraints.
    ///
    /// Layout engines operate on the frame dimensions; Wayland configure
    /// requests still use the client dimensions. An absent maximum remains
    /// unbounded and is never converted into a fabricated finite size.
    pub fn frame_constraints_for_client(
        constraints: SizeConstraints,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<SizeConstraints, GeometryError> {
        let min = Self::frame_size_for_client(constraints.min, metrics, state)?;
        let max = match constraints.max {
            Some(max) => {
                if !max.width.is_finite() || !max.height.is_finite() {
                    return Err(GeometryError::InvalidClientSize);
                }
                let frame_max = Self::expand_max_axes(max, metrics, state)?;
                if (frame_max.width > 0.0 && frame_max.width < min.width)
                    || (frame_max.height > 0.0 && frame_max.height < min.height)
                {
                    return Err(GeometryError::InvalidClientSize);
                }
                Some(frame_max)
            }
            None => None,
        };
        Ok(SizeConstraints { min, max })
    }

    /// Convert outer frame constraints back into client configure constraints.
    pub fn client_constraints_for_frame(
        constraints: SizeConstraints,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<SizeConstraints, GeometryError> {
        let min = Self::client_size_for_frame(constraints.min, metrics, state)?;
        let max = match constraints.max {
            Some(max) => {
                if !max.width.is_finite() || !max.height.is_finite() {
                    return Err(GeometryError::InvalidClientSize);
                }
                let client_max = Self::shrink_max_axes(max, metrics, state)?;
                if (client_max.width > 0.0 && client_max.width < min.width)
                    || (client_max.height > 0.0 && client_max.height < min.height)
                {
                    return Err(GeometryError::InvalidClientSize);
                }
                Some(client_max)
            }
            None => None,
        };
        Ok(SizeConstraints { min, max })
    }

    fn expand_max_axes(
        max: Size,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Size, GeometryError> {
        if state == WindowState::Fullscreen {
            return Ok(max);
        }
        metrics.validate()?;
        let horizontal = 2.0 * metrics.border_width;
        let vertical = metrics.titlebar_height + horizontal;
        let width = if max.width > 0.0 {
            max.width + horizontal
        } else {
            max.width
        };
        let height = if max.height > 0.0 {
            max.height + vertical
        } else {
            max.height
        };
        if !width.is_finite() || !height.is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        Ok(Size::new(width, height))
    }

    fn shrink_max_axes(
        max: Size,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Size, GeometryError> {
        if state == WindowState::Fullscreen {
            return Ok(max);
        }
        metrics.validate()?;
        let horizontal = 2.0 * metrics.border_width;
        let vertical = metrics.titlebar_height + horizontal;
        let width = if max.width > 0.0 {
            max.width - horizontal
        } else {
            max.width
        };
        let height = if max.height > 0.0 {
            max.height - vertical
        } else {
            max.height
        };
        if !width.is_finite()
            || !height.is_finite()
            || (max.width > 0.0 && width <= 0.0)
            || (max.height > 0.0 && height <= 0.0)
        {
            return Err(GeometryError::InvalidClientSize);
        }
        Ok(Size::new(width, height))
    }

    /// Target client origin inside a frame for a stable window state.
    ///
    /// Fullscreen removes all SSD extents. Normal and maximized windows keep
    /// the same client origin because both use compositor-owned decorations.
    pub fn client_offset_for_state(
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Point, GeometryError> {
        if state == WindowState::Fullscreen {
            return Ok(Point { x: 0.0, y: 0.0 });
        }
        metrics.validate()?;
        Ok(Point {
            x: metrics.border_width,
            y: metrics.border_width + metrics.titlebar_height,
        })
    }

    /// Interpolate a client origin during a state transition and round it once
    /// to the output's physical pixel grid.
    ///
    /// The caller supplies the animation progress from niri. Values outside
    /// [0, 1] are rejected rather than silently producing an invalid offset.
    pub fn interpolate_client_offset(
        from: Point,
        to: Point,
        progress: f64,
        scale: f64,
    ) -> Result<Point, GeometryError> {
        if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
            return Err(GeometryError::InvalidProgress);
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(GeometryError::InvalidScale);
        }
        if [from.x, from.y, to.x, to.y]
            .iter()
            .any(|value| !value.is_finite())
        {
            return Err(GeometryError::InvalidRect);
        }
        // Preserve exact stable-state origins. Only intermediate animation
        // samples need snapping to the physical-pixel grid.
        if progress == 0.0 {
            return Ok(from);
        }
        if progress == 1.0 {
            return Ok(to);
        }
        let x = from.x + (to.x - from.x) * progress;
        let y = from.y + (to.y - from.y) * progress;
        let x = (x * scale).round() / scale;
        let y = (y * scale).round() / scale;
        if !x.is_finite() || !y.is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        Ok(Point { x, y })
    }

    /// Client surface origin relative to the outer tile's top-left corner.
    pub fn client_offset(&self) -> Point {
        Point {
            x: self.client_rect.x,
            y: self.client_rect.y,
        }
    }

    pub fn calculate(
        client_size: Size,
        metrics: WindowChromeMetrics,
        state: WindowState,
    ) -> Result<Self, GeometryError> {
        if !client_size.width.is_finite()
            || !client_size.height.is_finite()
            || client_size.width <= 0.0
            || client_size.height <= 0.0
        {
            return Err(GeometryError::InvalidClientSize);
        }

        if state == WindowState::Fullscreen {
            let frame = Rect::new(0.0, 0.0, client_size.width, client_size.height);
            return Ok(Self {
                state,
                frame_rect: frame,
                client_rect: frame,
                titlebar_rect: None,
                title_rect: None,
                control_rects: [None; 3],
                drag_rect: None,
                frame_size: client_size,
            });
        }

        metrics.validate()?;

        let border = metrics.border_width;
        let frame_width = client_size.width + 2.0 * border;
        let frame_height = client_size.height + metrics.titlebar_height + 2.0 * border;
        if !frame_width.is_finite() || !frame_height.is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        let frame = Rect::new(0.0, 0.0, frame_width, frame_height);
        let titlebar = Rect::new(border, border, client_size.width, metrics.titlebar_height);
        let client = Rect::new(
            border,
            border + metrics.titlebar_height,
            client_size.width,
            client_size.height,
        );

        let hit = metrics.control_hit_size;
        let step = hit + metrics.control_gap;
        let controls_end = metrics.horizontal_padding + 3.0 * hit + 2.0 * metrics.control_gap;
        if !controls_end.is_finite() || !(2.0 * controls_end).is_finite() {
            return Err(GeometryError::GeometryOverflow);
        }
        if client_size.width <= 2.0 * controls_end {
            return Err(GeometryError::ClientTooNarrow);
        }

        let y = border + (metrics.titlebar_height - hit) / 2.0;
        let control_rects = [
            Some(Rect::new(metrics.horizontal_padding + border, y, hit, hit)),
            Some(Rect::new(
                metrics.horizontal_padding + border + step,
                y,
                hit,
                hit,
            )),
            Some(Rect::new(
                metrics.horizontal_padding + border + 2.0 * step,
                y,
                hit,
                hit,
            )),
        ];

        // Reserve equal safe margins on both sides so the title remains
        // geometrically centered even though controls occupy the left side.
        let safe_side = controls_end + border;
        let title_width = (frame_width - 2.0 * safe_side).max(0.0);
        let title = Rect::new(
            (frame_width - title_width) / 2.0,
            border,
            title_width,
            metrics.titlebar_height,
        );
        // The full titlebar is eligible for dragging. hit_test checks the
        // control hitboxes first, so controls always take precedence.
        let drag = titlebar;

        Ok(Self {
            state,
            frame_rect: frame,
            client_rect: client,
            titlebar_rect: Some(titlebar),
            title_rect: Some(title),
            control_rects,
            drag_rect: Some(drag),
            frame_size: Size::new(frame_width, frame_height),
        })
    }

    pub fn hit_test(&self, point: Point) -> HitTarget {
        if self.state != WindowState::Fullscreen {
            let controls = [
                WindowControl::Close,
                WindowControl::Minimize,
                WindowControl::ToggleMaximize,
            ];
            for (rect, control) in self.control_rects.iter().zip(controls) {
                if rect.is_some_and(|rect| rect.contains(point)) {
                    return HitTarget::Control(control);
                }
            }
            if self.drag_rect.is_some_and(|rect| rect.contains(point)) {
                return HitTarget::Drag;
            }
        }

        if self.client_rect.contains(point) {
            HitTarget::Client
        } else if self.frame_rect.contains(point) {
            HitTarget::Frame
        } else {
            HitTarget::Outside
        }
    }
}
