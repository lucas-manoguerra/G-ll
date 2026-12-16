use goll_window_chrome::{
    GeometryError, HitTarget, Point, Rect, Size, SizeConstraints, WindowChromeGeometry,
    WindowChromeMetrics, WindowControl, WindowState,
};

fn geometry(width: f64, height: f64, state: WindowState) -> WindowChromeGeometry {
    WindowChromeGeometry::calculate(
        Size::new(width, height),
        WindowChromeMetrics::default(),
        state,
    )
    .expect("valid test geometry")
}

#[test]
fn frame_reserves_chrome_without_changing_client_size() {
    let g = geometry(800.0, 600.0, WindowState::Normal);
    assert_eq!(g.client_rect.width, 800.0);
    assert_eq!(g.client_rect.height, 600.0);
    assert_eq!(g.frame_size, Size::new(802.0, 642.0));
    assert_eq!(g.client_rect.y, 41.0);
}

#[test]
fn title_is_centered_on_the_complete_frame() {
    let g = geometry(800.0, 600.0, WindowState::Normal);
    let title = g.title_rect.unwrap();
    assert_eq!(title.x + title.width / 2.0, g.frame_rect.width / 2.0);
    assert!(title.x >= 117.0);
}

#[test]
fn controls_are_separate_and_take_priority_over_drag() {
    let g = geometry(800.0, 600.0, WindowState::Normal);
    let controls = g.control_rects.map(Option::unwrap);
    for pair in controls.windows(2) {
        assert!(pair[0].x + pair[0].width <= pair[1].x);
    }
    let drag = g.drag_rect.unwrap();
    assert!(drag.contains(Point {
        x: controls[0].x + 2.0,
        y: controls[0].y + 2.0
    }));
    assert_eq!(
        g.hit_test(Point {
            x: controls[0].x + 2.0,
            y: controls[0].y + 2.0
        }),
        HitTarget::Control(WindowControl::Close)
    );
    assert_eq!(
        g.hit_test(Point {
            x: controls[2].x + controls[2].width + 12.0,
            y: drag.y + 2.0
        }),
        HitTarget::Drag
    );
}

#[test]
fn fullscreen_has_no_decoration_or_controls() {
    let g = geometry(1920.0, 1080.0, WindowState::Fullscreen);
    assert_eq!(g.frame_rect, Rect::new(0.0, 0.0, 1920.0, 1080.0));
    assert_eq!(g.client_rect, g.frame_rect);
    assert!(g.titlebar_rect.is_none());
    assert!(g.control_rects.iter().all(Option::is_none));
    assert_eq!(g.hit_test(Point { x: 10.0, y: 10.0 }), HitTarget::Client);
}

#[test]
fn maximized_keeps_ssd_geometry_for_output_constraints() {
    let g = geometry(1920.0, 1040.0, WindowState::Maximized);
    assert!(g.titlebar_rect.is_some());
    assert_eq!(g.client_rect.height, 1040.0);
}

#[test]
fn physical_edges_are_rounded_once_at_common_hidpi_scales() {
    let rect = Rect::new(1.0, 2.0, 40.0, 20.0);
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let physical = rect.to_physical(scale).unwrap();
        assert_eq!(physical.x, (1.0 * scale).round() as i32);
        assert_eq!(physical.y, (2.0 * scale).round() as i32);
        assert_eq!(
            physical.width,
            (41.0 * scale).round() as u32 - physical.x as u32
        );
        assert_eq!(
            physical.height,
            (22.0 * scale).round() as u32 - physical.y as u32
        );
    }
}

#[test]
fn rejects_invalid_dimensions_and_scales() {
    assert_eq!(
        WindowChromeGeometry::calculate(
            Size::new(0.0, 10.0),
            WindowChromeMetrics::default(),
            WindowState::Normal,
        ),
        Err(GeometryError::InvalidClientSize)
    );
    assert_eq!(
        Rect::new(0.0, 0.0, 10.0, 10.0).to_physical(0.0),
        Err(GeometryError::InvalidScale)
    );
    assert_eq!(
        Rect::new(0.0, 0.0, -1.0, 10.0).to_physical(1.0),
        Err(GeometryError::InvalidRect)
    );
}

#[test]
fn rejects_windows_too_narrow_for_the_control_group() {
    let result = WindowChromeGeometry::calculate(
        Size::new(100.0, 300.0),
        WindowChromeMetrics::default(),
        WindowState::Normal,
    );
    assert_eq!(result, Err(GeometryError::ClientTooNarrow));
    let no_title_room = WindowChromeGeometry::calculate(
        Size::new(232.0, 300.0),
        WindowChromeMetrics::default(),
        WindowState::Normal,
    );
    assert_eq!(no_title_room, Err(GeometryError::ClientTooNarrow));
}

#[test]
fn rejects_geometry_arithmetic_overflow() {
    let result = WindowChromeGeometry::calculate(
        Size::new(1000.0, 100.0),
        WindowChromeMetrics {
            border_width: f64::MAX,
            ..WindowChromeMetrics::default()
        },
        WindowState::Normal,
    );
    assert_eq!(result, Err(GeometryError::GeometryOverflow));
}

#[test]
fn rejects_physical_coordinate_and_extent_overflow() {
    assert_eq!(
        Rect::new(1.0, 0.0, 1.0, 1.0).to_physical(f64::MAX),
        Err(GeometryError::PhysicalOutOfRange)
    );
    assert_eq!(
        Rect::new(i32::MAX as f64, 0.0, 2.0, 1.0).to_physical(1.0),
        Err(GeometryError::PhysicalOutOfRange)
    );
}

#[test]
fn tile_and_client_sizes_round_trip_for_normal_and_maximized_windows() {
    let metrics = WindowChromeMetrics::default();
    let client = Size::new(800.0, 600.0);

    for state in [WindowState::Normal, WindowState::Maximized] {
        let frame = WindowChromeGeometry::frame_size_for_client(client, metrics, state).unwrap();
        assert_eq!(frame, Size::new(802.0, 642.0));
        let restored = WindowChromeGeometry::client_size_for_frame(frame, metrics, state).unwrap();
        assert_eq!(restored, client);
    }
}

#[test]
fn fullscreen_tile_size_is_identical_to_client_size() {
    let client = Size::new(1920.0, 1080.0);
    let frame = WindowChromeGeometry::frame_size_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Fullscreen,
    )
    .unwrap();

    assert_eq!(frame, client);
    assert_eq!(
        WindowChromeGeometry::client_size_for_frame(
            frame,
            WindowChromeMetrics::default(),
            WindowState::Fullscreen,
        )
        .unwrap(),
        client
    );
}

#[test]
fn client_offset_reserves_titlebar_without_changing_surface_size() {
    let client_size = Size::new(800.0, 600.0);
    let geometry = WindowChromeGeometry::calculate(
        client_size,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();

    assert_eq!(geometry.client_offset(), Point { x: 1.0, y: 41.0 });
    assert_eq!(geometry.client_rect.width, client_size.width);
    assert_eq!(geometry.client_rect.height, client_size.height);
}

#[test]
fn rejects_frame_sizes_that_cannot_contain_client_and_chrome() {
    assert_eq!(
        WindowChromeGeometry::client_size_for_frame(
            Size::new(100.0, 20.0),
            WindowChromeMetrics::default(),
            WindowState::Normal,
        ),
        Err(GeometryError::InvalidClientSize)
    );
}

#[test]
fn state_offsets_keep_ssd_for_maximized_and_remove_it_for_fullscreen() {
    let metrics = WindowChromeMetrics::default();
    let normal =
        WindowChromeGeometry::client_offset_for_state(metrics, WindowState::Normal).unwrap();
    let maximized =
        WindowChromeGeometry::client_offset_for_state(metrics, WindowState::Maximized).unwrap();
    let fullscreen =
        WindowChromeGeometry::client_offset_for_state(metrics, WindowState::Fullscreen).unwrap();

    assert_eq!(normal, Point { x: 1.0, y: 41.0 });
    assert_eq!(maximized, normal);
    assert_eq!(fullscreen, Point { x: 0.0, y: 0.0 });
}

#[test]
fn animated_client_offset_interpolates_and_rounds_at_output_scale() {
    let from = Point { x: 1.0, y: 41.0 };
    let to = Point { x: 0.0, y: 0.0 };

    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, 0.0, 1.25).unwrap(),
        from
    );
    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, 1.0, 1.25).unwrap(),
        to
    );
    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, 0.5, 2.0).unwrap(),
        Point { x: 0.5, y: 20.5 }
    );
}

#[test]
fn animated_client_offset_rejects_invalid_progress_and_scale() {
    let from = Point { x: 1.0, y: 41.0 };
    let to = Point { x: 0.0, y: 0.0 };

    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, f64::NAN, 1.0),
        Err(GeometryError::InvalidProgress)
    );
    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, 1.1, 1.0),
        Err(GeometryError::InvalidProgress)
    );
    assert_eq!(
        WindowChromeGeometry::interpolate_client_offset(from, to, 0.5, 0.0),
        Err(GeometryError::InvalidScale)
    );
}

#[test]
fn client_constraints_expand_to_frame_and_preserve_unbounded_maximum() {
    let client = SizeConstraints {
        min: Size::new(320.0, 200.0),
        max: None,
    };

    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();

    assert_eq!(frame.min, Size::new(322.0, 242.0));
    assert_eq!(frame.max, None);

    let restored = WindowChromeGeometry::client_constraints_for_frame(
        frame,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();
    assert_eq!(restored, client);
}

#[test]
fn finite_maximum_constraints_expand_and_round_trip() {
    let client = SizeConstraints {
        min: Size::new(320.0, 200.0),
        max: Some(Size::new(1280.0, 720.0)),
    };

    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Maximized,
    )
    .unwrap();

    assert_eq!(frame.min, Size::new(322.0, 242.0));
    assert_eq!(frame.max, Some(Size::new(1282.0, 762.0)));
    assert_eq!(
        WindowChromeGeometry::client_constraints_for_frame(
            frame,
            WindowChromeMetrics::default(),
            WindowState::Maximized,
        )
        .unwrap(),
        client
    );
}

#[test]
fn fullscreen_constraints_do_not_add_ssd_extents() {
    let client = SizeConstraints {
        min: Size::new(320.0, 200.0),
        max: Some(Size::new(1920.0, 1080.0)),
    };

    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Fullscreen,
    )
    .unwrap();

    assert_eq!(frame, client);
}


#[test]
fn maximum_constraints_preserve_unbounded_axes_independently() {
    let client = SizeConstraints {
        min: Size::new(80.0, 40.0),
        max: Some(Size::new(0.0, 720.0)),
    };
    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();
    assert_eq!(frame.min, Size::new(82.0, 82.0));
    assert_eq!(frame.max, Some(Size::new(0.0, 762.0)));
    assert_eq!(
        WindowChromeGeometry::client_constraints_for_frame(
            frame,
            WindowChromeMetrics::default(),
            WindowState::Normal,
        )
        .unwrap(),
        client
    );
}

#[test]
fn maximum_constraints_preserve_negative_unbounded_axis_sentinel() {
    let client = SizeConstraints {
        min: Size::new(80.0, 40.0),
        max: Some(Size::new(-1.0, 720.0)),
    };
    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();
    assert_eq!(frame.max, Some(Size::new(-1.0, 762.0)));
    assert_eq!(
        WindowChromeGeometry::client_constraints_for_frame(
            frame,
            WindowChromeMetrics::default(),
            WindowState::Normal,
        )
        .unwrap(),
        client
    );
}

#[test]
fn size_constraint_conversion_does_not_impose_titlebar_hitbox_minimums() {
    let client = SizeConstraints {
        min: Size::new(80.0, 40.0),
        max: None,
    };
    let frame = WindowChromeGeometry::frame_constraints_for_client(
        client,
        WindowChromeMetrics::default(),
        WindowState::Normal,
    )
    .unwrap();
    assert_eq!(frame.min, Size::new(82.0, 82.0));
    assert_eq!(
        WindowChromeGeometry::client_constraints_for_frame(
            frame,
            WindowChromeMetrics::default(),
            WindowState::Normal,
        )
        .unwrap(),
        client
    );
}
