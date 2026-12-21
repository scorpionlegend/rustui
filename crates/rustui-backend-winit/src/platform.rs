//! The winit implementation of RustUI's platform contract.

use std::collections::HashMap;

use rustui_core::event::{
    DragData, DragDropEvent, Event, FocusEvent, PointerButton, PointerEvent, PointerKind,
    WheelEvent,
};
use rustui_core::geometry::Point;
use rustui_core::id::WindowId;
use rustui_platform::accessibility::AccessibilityAdapter;
use rustui_platform::platform::{Platform, PlatformApp, PlatformCtx, WindowHost};
use rustui_platform::window::{PlatformError, WindowBackend};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::window::WindowId as WinitWindowId;

use crate::clipboard::WinitClipboard;
use crate::convert;
#[cfg(target_os = "windows")]
use crate::tsf::TsfThread;
use crate::window::{UserEvent, WinitWindow};

/// RustUI platform backend built on winit.
#[derive(Debug, Default)]
pub struct WinitPlatform;

impl WinitPlatform {
    /// Creates the backend.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Platform for WinitPlatform {
    fn run(&mut self, app: &mut dyn PlatformApp) -> Result<(), PlatformError> {
        let event_loop = EventLoop::<UserEvent>::with_user_event()
            .build()
            .map_err(|error| PlatformError::Backend(error.to_string()))?;
        let proxy = event_loop.create_proxy();
        #[cfg(target_os = "windows")]
        let tsf = TsfThread::new();
        let mut winit_app = WinitApp {
            app,
            windows: HashMap::new(),
            clipboard: WinitClipboard::new(),
            modifiers: ModifiersState::default(),
            cursor_position: Point::ZERO,
            proxy,
            #[cfg(target_os = "windows")]
            tsf,
        };
        event_loop
            .run_app(&mut winit_app)
            .map_err(|error| PlatformError::Backend(error.to_string()))
    }
}

struct WinitApp<'a> {
    app: &'a mut dyn PlatformApp,
    windows: HashMap<WindowId, WinitWindow>,
    clipboard: WinitClipboard,
    modifiers: ModifiersState,
    cursor_position: Point,
    proxy: EventLoopProxy<UserEvent>,
    #[cfg(target_os = "windows")]
    tsf: Option<TsfThread>,
}

impl WinitApp<'_> {
    fn rustui_window_id(&self, window_id: WinitWindowId) -> Option<WindowId> {
        self.windows.iter().find_map(|(id, window)| {
            if window.winit_id() == window_id {
                Some(*id)
            } else {
                None
            }
        })
    }

    fn with_ctx(
        &mut self,
        event_loop: &ActiveEventLoop,
        callback: impl FnOnce(&mut dyn PlatformApp, &mut PlatformCtx<'_>),
    ) {
        let mut host = WinitWindowHost {
            event_loop,
            windows: &mut self.windows,
            proxy: &self.proxy,
            #[cfg(target_os = "windows")]
            tsf: self.tsf.as_ref(),
        };
        let mut ctx = PlatformCtx::new(&mut self.clipboard, &mut host);
        callback(self.app, &mut ctx);
    }

    fn dispatch(&mut self, event_loop: &ActiveEventLoop, window: WindowId, event: Event) {
        self.with_ctx(event_loop, |app, ctx| app.event(ctx, window, &event));
    }

    fn drain_ime_events(&mut self, event_loop: &ActiveEventLoop, window: WindowId) {
        for _ in 0..8 {
            let events = self
                .windows
                .get(&window)
                .map(WinitWindow::take_ime_events)
                .unwrap_or_default();
            if events.is_empty() {
                break;
            }
            for event in events {
                self.dispatch(event_loop, window, Event::Ime(event));
            }
        }
    }

    fn pointer_event(&self, kind: PointerKind, button: Option<PointerButton>) -> PointerEvent {
        let mut event = PointerEvent::new(self.cursor_position, kind)
            .with_modifiers(convert::modifiers(self.modifiers));
        if let Some(button) = button {
            event = event.with_button(button);
        }
        event
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop, window: WindowId) {
        let result = {
            let mut host = WinitWindowHost {
                event_loop,
                windows: &mut self.windows,
                proxy: &self.proxy,
                #[cfg(target_os = "windows")]
                tsf: self.tsf.as_ref(),
            };
            let mut ctx = PlatformCtx::new(&mut self.clipboard, &mut host);
            self.app.redraw(&mut ctx, window)
        };

        match result {
            Ok(scene) => {
                // The renderer that consumes scenes is the next milestone.
                let _ = scene;
                if let Some(ime) = self.app.ime_context(window)
                    && let Some(window) = self.windows.get_mut(&window)
                {
                    println!(
                        "backend: IME context allowed={} caret={:?}",
                        ime.allowed, ime.cursor_area
                    );
                    window.set_ime_allowed(ime.allowed);
                    window.set_ime_cursor_area(ime.cursor_area);
                    if let Some(surrounding) = ime.surrounding_text {
                        window.set_ime_surrounding_text(
                            Some(&surrounding.text),
                            surrounding.selection,
                        );
                    }
                } else {
                    println!("backend: no IME context");
                }
                // Check for IME changes via TSF text store polling (fallback when composition sink is unavailable)
                if let Some(winit_window) = self.windows.get(&window) {
                    if let Some(tsf) = winit_window.tsf() {
                        tsf.check_ime_changes();
                    }
                }
            }
            Err(error) => {
                eprintln!("RustUI redraw failed: {error}");
                event_loop.exit();
            }
        }
    }
}

impl ApplicationHandler<UserEvent> for WinitApp<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.with_ctx(event_loop, |app, ctx| app.resumed(ctx));
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.with_ctx(event_loop, |app, ctx| app.suspended(ctx));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Close(id) => {
                self.windows.remove(&id);
                if self.windows.is_empty() {
                    event_loop.exit();
                }
            }
            UserEvent::Accessibility(event) => {
                if let Some(id) = self.rustui_window_id(event.window_id)
                    && let Some(window) = self.windows.get_mut(&id)
                {
                    window.handle_accesskit_event(event.window_event);
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WinitWindowId,
        event: WindowEvent,
    ) {
        let Some(rustui_id) = self.rustui_window_id(window_id) else {
            return;
        };
        let scale = self
            .windows
            .get(&rustui_id)
            .map_or(1.0, WindowBackend::scale_factor);

        if let Some(window) = self.windows.get_mut(&rustui_id) {
            window.process_accessibility_event(&event);
        }

        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                self.windows.remove(&rustui_id);
                if self.windows.is_empty() {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop, rustui_id),
            WindowEvent::Resized(size) => {
                let event = Event::Resized(convert::logical_size(size, scale));
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let event = Event::ScaleFactorChanged(scale_factor as f32);
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::Focused(focused) => {
                if focused
                    && let Some(window) = self.windows.get(&rustui_id)
                {
                    window.focus_ime();
                }
                let event = Event::Focus(if focused {
                    FocusEvent::Gained
                } else {
                    FocusEvent::Lost
                });
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_position = convert::logical_position(position, scale);
                let event = Event::Pointer(self.pointer_event(PointerKind::Move, None));
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::CursorEntered { .. } => {
                let event = Event::Pointer(self.pointer_event(PointerKind::Enter, None));
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::CursorLeft { .. } => {
                let event = Event::Pointer(self.pointer_event(PointerKind::Leave, None));
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let kind = match state {
                    ElementState::Pressed => PointerKind::Down,
                    ElementState::Released => PointerKind::Up,
                };
                let event =
                    Event::Pointer(self.pointer_event(kind, Some(convert::mouse_button(button))));
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (delta, unit) = convert::wheel_delta(delta, scale);
                let event = Event::Wheel(WheelEvent {
                    position: self.cursor_position,
                    delta,
                    unit,
                    modifiers: convert::modifiers(self.modifiers),
                });
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if !is_synthetic {
                    let event = Event::Keyboard(convert::keyboard(
                        event,
                        convert::modifiers(self.modifiers),
                    ));
                    self.dispatch(event_loop, rustui_id, event);
                }
            }
            WindowEvent::Ime(ime) => {
                if self
                    .windows
                    .get(&rustui_id)
                    .is_some_and(WinitWindow::has_tsf)
                {
                    println!("winit IME ignored because TSF is active: {ime:?}");
                } else {
                    let event = Event::Ime(convert::ime(ime));
                    self.dispatch(event_loop, rustui_id, event);
                }
            }
            WindowEvent::HoveredFile(path) => {
                let event = Event::DragDrop(DragDropEvent::Enter {
                    position: self.cursor_position,
                    data: DragData {
                        files: vec![path],
                        ..DragData::default()
                    },
                });
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::HoveredFileCancelled => {
                let event = Event::DragDrop(DragDropEvent::Leave);
                self.dispatch(event_loop, rustui_id, event);
            }
            WindowEvent::DroppedFile(path) => {
                let event = Event::DragDrop(DragDropEvent::Drop {
                    position: self.cursor_position,
                    data: DragData {
                        files: vec![path],
                        ..DragData::default()
                    },
                });
                self.dispatch(event_loop, rustui_id, event);
            }
            _ => {}
        }

        self.drain_ime_events(event_loop, rustui_id);
    }
}

struct WinitWindowHost<'a> {
    event_loop: &'a ActiveEventLoop,
    windows: &'a mut HashMap<WindowId, WinitWindow>,
    proxy: &'a EventLoopProxy<UserEvent>,
    #[cfg(target_os = "windows")]
    tsf: Option<&'a TsfThread>,
}

impl WindowHost for WinitWindowHost<'_> {
    fn create_window(
        &mut self,
        options: rustui_platform::window::WindowOptions,
    ) -> Result<WindowId, PlatformError> {
        let window = WinitWindow::create(
            self.event_loop,
            options,
            self.proxy.clone(),
            #[cfg(target_os = "windows")]
            self.tsf,
        )?;
        let id = WindowBackend::id(&window);
        self.windows.insert(id, window);
        Ok(id)
    }

    fn window_mut(&mut self, id: WindowId) -> Option<&mut (dyn WindowBackend + 'static)> {
        self.windows
            .get_mut(&id)
            .map(|window| window as &mut (dyn WindowBackend + 'static))
    }

    fn accessibility(&mut self, id: WindowId) -> Option<&mut (dyn AccessibilityAdapter + 'static)> {
        self.windows
            .get_mut(&id)
            .map(|window| window.accessibility_mut())
    }
}
