//! Native window implemented with winit.

use std::ops::Range;

use etui_core::geometry::{Point, Rect, Size};
use etui_core::id::WindowId;
use etui_core::ime::ImeEvent;
use etui_platform::accessibility::AccessibilityAdapter;
use etui_platform::window::{CursorIcon, MonitorInfo, PlatformError, WindowBackend, WindowOptions};
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::{
    CursorIcon as WinitCursorIcon, Window, WindowAttributes, WindowId as WinitWindowId,
};

use crate::accessibility::WinitAccessibility;
#[cfg(target_os = "windows")]
use crate::tsf::{TsfThread, TsfWindow};

/// Internal wake-up events sent to the winit event loop.
#[derive(Debug)]
pub(crate) enum UserEvent {
    /// Close the window with this ETUI ID.
    Close(WindowId),
    /// An AccessKit event for a window.
    Accessibility(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Accessibility(event)
    }
}

/// A window created by the winit backend.
pub struct WinitWindow {
    id: WindowId,
    window: Window,
    proxy: EventLoopProxy<UserEvent>,
    ime_surrounding: Option<(String, Range<usize>)>,
    accessibility: WinitAccessibility,
    #[cfg(target_os = "windows")]
    tsf: Option<TsfWindow>,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    native_ime: isize,
}

impl WinitWindow {
    pub(crate) fn create(
        event_loop: &ActiveEventLoop,
        options: WindowOptions,
        proxy: EventLoopProxy<UserEvent>,
        #[cfg(target_os = "windows")] tsf: Option<&TsfThread>,
    ) -> Result<Self, PlatformError> {
        let mut attributes = WindowAttributes::default()
            .with_title(options.title)
            .with_inner_size(LogicalSize::new(
                f64::from(options.size.width),
                f64::from(options.size.height),
            ))
            .with_resizable(options.resizable)
            .with_decorations(options.decorations)
            .with_transparent(options.transparent)
            .with_visible(false);

        if let Some(min_size) = options.min_size {
            attributes = attributes.with_min_inner_size(LogicalSize::new(
                f64::from(min_size.width),
                f64::from(min_size.height),
            ));
        }

        let window = event_loop
            .create_window(attributes)
            .map_err(|error| PlatformError::Backend(error.to_string()))?;

        // AccessKit requires the adapter to exist before the window is shown.
        let accessibility = WinitAccessibility::new(
            event_loop,
            &window,
            proxy.clone(),
            window.scale_factor() as f32,
        );
        #[cfg(target_os = "windows")]
        let tsf_window = tsf.and_then(|tsf| tsf.attach(&window));
        window.set_visible(true);

        let mut native = Self {
            id: WindowId::next(),
            window,
            proxy,
            ime_surrounding: None,
            accessibility,
            #[cfg(target_os = "windows")]
            tsf: tsf_window,
            native_ime: 0,
        };
        #[cfg(target_os = "windows")]
        {
            native.native_ime = crate::windows_ime::install(&native.window).unwrap_or(0);
        }
        Ok(native)
    }

    /// The underlying winit window ID.
    pub(crate) fn winit_id(&self) -> WinitWindowId {
        self.window.id()
    }

    /// Forwards a winit event to the window's accessibility adapter.
    pub(crate) fn process_accessibility_event(&mut self, event: &winit::event::WindowEvent) {
        self.accessibility.process_event(&self.window, event);
    }

    /// Handles an AccessKit event delivered through the event-loop proxy.
    pub(crate) fn handle_accesskit_event(&mut self, event: accesskit_winit::WindowEvent) {
        match event {
            accesskit_winit::WindowEvent::InitialTreeRequested => self.window.request_redraw(),
            accesskit_winit::WindowEvent::ActionRequested(request) => {
                self.accessibility.push_action(request);
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {
                self.accessibility.clear_actions();
            }
        }
    }

    /// The window's accessibility adapter.
    pub(crate) fn accessibility_mut(&mut self) -> &mut (dyn AccessibilityAdapter + 'static) {
        &mut self.accessibility
    }

    /// The surrounding text last reported to the IME.
    ///
    /// On Windows the value is also supplied to the IME through
    /// `WM_IME_REQUEST`. Other platforms retain it for future extensions
    /// because winit 0.30 does not expose a surrounding-text setter there.
    #[must_use]
    pub fn ime_surrounding_text(&self) -> Option<(&str, Range<usize>)> {
        self.ime_surrounding
            .as_ref()
            .map(|(text, selection)| (text.as_str(), selection.clone()))
    }

    /// Takes pending IME events produced by the Windows TSF text store.
    pub(crate) fn take_ime_events(&self) -> Vec<ImeEvent> {
        #[cfg(target_os = "windows")]
        {
            self.tsf
                .as_ref()
                .map(TsfWindow::take_events)
                .unwrap_or_default()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Vec::new()
        }
    }

    /// Whether the TSF composition sink is active.
    ///
    /// When it is not, the IME drives composition through legacy messages that
    /// winit already translates into [`winit::event::Ime`] events, so those
    /// events must not be suppressed.
    pub(crate) fn tsf_composition_active(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.tsf
                .as_ref()
                .is_some_and(TsfWindow::has_composition_sink)
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    /// Re-focuses the TSF document after the native window gains focus.
    pub(crate) fn focus_ime(&self) {
        #[cfg(target_os = "windows")]
        if let Some(tsf) = &self.tsf {
            tsf.focus();
        }
    }
}

impl WindowBackend for WinitWindow {
    fn id(&self) -> WindowId {
        self.id
    }

    fn size(&self) -> Size {
        let physical = self.window.inner_size();
        let scale = self.window.scale_factor().max(f64::EPSILON) as f32;
        Size::new(
            physical.width as f32 / scale,
            physical.height as f32 / scale,
        )
    }

    fn scale_factor(&self) -> f32 {
        self.window.scale_factor() as f32
    }

    fn request_redraw(&mut self) {
        self.window.request_redraw();
    }

    fn set_title(&mut self, title: &str) {
        self.window.set_title(title);
    }

    fn set_ime_allowed(&mut self, allowed: bool) {
        self.window.set_ime_allowed(allowed);
    }

    fn set_ime_cursor_area(&mut self, area: Rect) {
        let scale = self.window.scale_factor();
        let x = (f64::from(area.x) * scale).max(0.0).round() as i32;
        let y = (f64::from(area.y) * scale).max(0.0).round() as i32;
        let width = (f64::from(area.width) * scale).max(1.0).round() as u32;
        let height = (f64::from(area.height) * scale).max(1.0).round() as u32;
        #[cfg(target_os = "windows")]
        if self.native_ime != 0 {
            crate::windows_ime::set_caret_area(self.native_ime, x, y, width as i32, height as i32);
        }
        #[cfg(target_os = "windows")]
        if let Some(tsf) = &self.tsf {
            tsf.set_caret(x, y, width as i32, height as i32);
        }
        self.window.set_ime_cursor_area(
            PhysicalPosition::new(x, y),
            PhysicalSize::new(width, height),
        );
    }

    fn set_ime_surrounding_text(&mut self, text: Option<&str>, selection: Range<usize>) {
        #[cfg(target_os = "windows")]
        if self.native_ime != 0 {
            crate::windows_ime::set_surrounding_text(self.native_ime, text, selection.clone());
        }
        #[cfg(target_os = "windows")]
        if let Some(tsf) = &self.tsf {
            tsf.set_surrounding_text(text, selection.clone());
        }
        self.ime_surrounding = text.map(|text| (text.to_owned(), selection));
    }

    fn set_cursor(&mut self, cursor: CursorIcon) {
        self.window.set_cursor(cursor_icon(cursor));
    }

    fn outer_position(&self) -> Option<Point> {
        self.window.outer_position().ok().map(|p| {
            let p = p.to_logical::<f64>(self.window.scale_factor());
            Point::new(p.x as f32, p.y as f32)
        })
    }

    fn set_outer_position(&mut self, position: Point) {
        self.window.set_outer_position(winit::dpi::LogicalPosition::new(position.x as f64, position.y as f64));
    }

    fn current_monitor(&self) -> Option<MonitorInfo> {
        self.window.current_monitor().map(|m| monitor_info(&m))
    }

    fn monitors(&self) -> Vec<MonitorInfo> {
        self.window.available_monitors().map(|m| monitor_info(&m)).collect()
    }

    fn close(&mut self) {
        let _ = self.proxy.send_event(UserEvent::Close(self.id));
    }
}

impl Drop for WinitWindow {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if self.native_ime != 0 {
            crate::windows_ime::uninstall(self.native_ime);
        }
    }
}

fn cursor_icon(cursor: CursorIcon) -> WinitCursorIcon {
    match cursor {
        CursorIcon::Default => WinitCursorIcon::Default,
        CursorIcon::Text => WinitCursorIcon::Text,
        CursorIcon::Pointer => WinitCursorIcon::Pointer,
        CursorIcon::Grab => WinitCursorIcon::Grab,
        CursorIcon::Grabbing => WinitCursorIcon::Grabbing,
        CursorIcon::ResizeHorizontal => WinitCursorIcon::EwResize,
        CursorIcon::ResizeVertical => WinitCursorIcon::NsResize,
        CursorIcon::Crosshair => WinitCursorIcon::Crosshair,
        CursorIcon::NotAllowed => WinitCursorIcon::NotAllowed,
        CursorIcon::Wait => WinitCursorIcon::Wait,
        _ => WinitCursorIcon::Default,
    }
}

fn monitor_info(m: &winit::monitor::MonitorHandle) -> MonitorInfo {
    let pos = m.position().to_logical::<f64>(m.scale_factor());
    let size = m.size().to_logical::<f64>(m.scale_factor());
    MonitorInfo {
        name: m.name(),
        position: Point::new(pos.x as f32, pos.y as f32),
        size: Size::new(size.width as f32, size.height as f32),
        scale_factor: m.scale_factor() as f32,
        is_primary: false,
    }
}
