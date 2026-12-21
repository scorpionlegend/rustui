//! A minimal TSF text-store integration for Windows.
//!
//! This is the application side of TSF: it owns an [`ITextStoreACP`]
//! implementation, a document manager and a context associated with the
//! window. IME composition is observed through
//! [`ITfContextOwnerCompositionSink`] and translated into RustUI
//! [`ImeEvent`]s.
//!
//! The text store mirrors the surrounding text supplied by the application.
//! It is not the application's document: committed edits are reported to the
//! focused [`TextInputClient`](rustui_core::text_input::TextInputClient), which
//! remains the owner of its own text and undo history.

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard};

use rustui_core::ime::ImeEvent;
use windows::Win32::Foundation::{
    E_INVALIDARG, E_NOTIMPL, E_UNEXPECTED, HWND, POINT, RECT,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, CLSID_TF_ThreadMgr, ITextStoreACP, ITextStoreACP_Impl,
    ITextStoreACPSink, ITfCompositionView, ITfContext, ITfContextOwnerCompositionSink,
    ITfContextOwnerCompositionSink_Impl, ITfDocumentMgr, ITfInputProcessorProfileMgr,
    ITfInputProcessorProfiles, ITfRange, ITfRangeACP, ITfSource, ITfThreadMgr,
    TEXT_STORE_LOCK_FLAGS, TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE, TF_POPF_ALL,
    TF_PROFILETYPE_INPUTPROCESSOR, TS_AE_END, TS_DEFAULT_SELECTION, TS_RT_PLAIN, TS_RUNINFO,
    TS_SELECTION_ACP, TS_STATUS, TS_TEXTCHANGE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{
    BOOL, GUID, HRESULT, Interface, PCWSTR, PWSTR, Ref, Result as WinResult, implement,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};

/// State shared between the TSF text store and the RustUI window.
pub(crate) struct ImeShared {
    text: Vec<u16>,
    selection: Range<usize>,
    caret: RECT,
    hwnd: HWND,
    events: VecDeque<ImeEvent>,
    sink: Option<ITextStoreACPSink>,
    /// Range of the active composition, while the IME is composing.
    composition: Option<Range<usize>>,
}

impl ImeShared {
    fn new(hwnd: HWND) -> Self {
        Self {
            text: Vec::new(),
            selection: 0..0,
            caret: RECT {
                left: 0,
                top: 0,
                right: 1,
                bottom: 1,
            },
            hwnd,
            events: VecDeque::new(),
            sink: None,
            composition: None,
        }
    }

    /// Mirrors the surrounding text and selection pushed by the application.
    pub(crate) fn set_surrounding_text(&mut self, text: Option<&str>, selection: Range<usize>) {
        let Some(text) = text else {
            self.text.clear();
            self.selection = 0..0;
            return;
        };
        self.text = text.encode_utf16().collect();
        let start = utf16_offset(text, selection.start);
        let end = utf16_offset(text, selection.end);
        self.selection = start.min(self.text.len())..end.min(self.text.len());
    }

    /// Updates the caret rectangle in physical client coordinates.
    pub(crate) fn set_caret(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.caret = RECT {
            left: x,
            top: y,
            right: x + width.max(1),
            bottom: y + height.max(1),
        };
    }

    /// Takes pending IME events for delivery to the application.
    pub(crate) fn drain_events(&mut self) -> Vec<ImeEvent> {
        self.events.drain(..).collect()
    }

    fn push_event(&mut self, event: ImeEvent) {
        println!("TSF event: {event:?}");
        self.events.push_back(event);
    }

    fn text_range(&self, range: Range<usize>) -> String {
        let start = range.start.min(self.text.len());
        let end = range.end.min(self.text.len()).max(start);
        String::from_utf16_lossy(&self.text[start..end])
    }
}

fn utf16_offset(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while byte > 0 && !text.is_char_boundary(byte) {
        byte -= 1;
    }
    text[..byte].encode_utf16().count()
}

fn hwnd_of(window: &winit::window::Window) -> Option<HWND> {
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };
    Some(HWND(win32.hwnd.get() as *mut core::ffi::c_void))
}

/// The TSF thread state. One instance is created per UI thread.
pub(crate) struct TsfThread {
    thread_manager: ITfThreadMgr,
    client_id: u32,
}

impl TsfThread {
    /// Initializes COM and TSF for the calling thread.
    pub(crate) fn new() -> Option<Self> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            println!("TSF: CoInitializeEx {hr:?}");
            let thread_manager: ITfThreadMgr =
                match CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER) {
                    Ok(manager) => manager,
                    Err(error) => {
                        println!("TSF: CoCreateInstance(ThreadMgr) failed: {error}");
                        return None;
                    }
                };
            let client_id = match thread_manager.Activate() {
                Ok(client_id) => client_id,
                Err(error) => {
                    println!("TSF: ITfThreadMgr::Activate failed: {error}");
                    return None;
                }
            };
            println!("TSF: thread manager activated, client id {client_id}");
            Some(Self {
                thread_manager,
                client_id,
            })
        }
    }

    /// Creates a document context and associates it with `hwnd`.
    pub(crate) fn attach(&self, window: &winit::window::Window) -> Option<TsfWindow> {
        let Some(hwnd) = hwnd_of(window) else {
            println!("TSF: no Win32 window handle");
            return None;
        };
        println!("TSF: attaching to window");
        let shared = Arc::new(Mutex::new(ImeShared::new(hwnd)));
        self.create_window(hwnd, shared)
    }

    /// Creates a document context and associates it with `hwnd`.
    fn create_window(&self, hwnd: HWND, shared: Arc<Mutex<ImeShared>>) -> Option<TsfWindow> {
        unsafe {
            let document_manager = match self.thread_manager.CreateDocumentMgr() {
                Ok(manager) => manager,
                Err(error) => {
                    println!("TSF: CreateDocumentMgr failed: {error}");
                    return None;
                }
            };
            let store: ITextStoreACP = TsfTextStore {
                shared: shared.clone(),
            }
            .into();

            let mut context: Option<ITfContext> = None;
            let mut edit_cookie = 0;
            if let Err(error) = document_manager.CreateContext(
                self.client_id,
                0,
                &store,
                &mut context,
                &mut edit_cookie,
            ) {
                println!("TSF: CreateContext failed: {error}");
                return None;
            }
            let context = context?;
            if let Err(error) = document_manager.Push(&context) {
                println!("TSF: Push failed: {error}");
                return None;
            }

            // Advise the owner composition sink before the IME attaches to the
            // context. Once the IME is active it occupies the context's advisor
            // slots and AdviseSink fails with TF_E_ADVISELIMIT.
            let source: ITfSource = match context.cast() {
                Ok(source) => source,
                Err(error) => {
                    println!("TSF: ITfSource cast failed: {error}");
                    return None;
                }
            };
            let composition_sink: ITfContextOwnerCompositionSink = match store.cast() {
                Ok(sink) => sink,
                Err(error) => {
                    println!("TSF: composition sink cast failed: {error}");
                    return None;
                }
            };
            let advised_sink = match source
                .AdviseSink(&ITfContextOwnerCompositionSink::IID, &composition_sink)
            {
                Ok(cookie) => {
                    println!("TSF: context ready, composition cookie {cookie}");
                    Some(composition_sink)
                }
                Err(error) => {
                    println!("TSF: composition sink unavailable: {error}");
                    None
                }
            };

            match self.thread_manager.AssociateFocus(hwnd, &document_manager) {
                Ok(previous) => println!("TSF: AssociateFocus ok, previous={previous:?}"),
                Err(error) => println!("TSF: AssociateFocus failed: {error}"),
            }
            self.activate_japanese_profile();

            Some(TsfWindow {
                document_manager,
                thread_manager: self.thread_manager.clone(),
                _context: context,
                _store: store,
                _composition_sink: advised_sink,
                shared,
            })
        }
    }

    #[allow(unsafe_code)]
    fn activate_japanese_profile(&self) {
        unsafe {
            let profiles: ITfInputProcessorProfiles = match CoCreateInstance(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                Ok(profiles) => profiles,
                Err(error) => {
                    println!("TSF: profile coclass failed: {error}");
                    return;
                }
            };
            let profiles: ITfInputProcessorProfileMgr = match profiles.cast() {
                Ok(profiles) => profiles,
                Err(error) => {
                    println!("TSF: profile manager failed: {error}");
                    return;
                }
            };
            let clsid = GUID::from_u128(0x03B5835F_F03C_411B_9CE2_AA23E1171E36);
            let profile = GUID::from_u128(0xA76C93D9_5523_4E90_AAFA_4DB112F9AC76);
            match profiles.ActivateProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                0x0411,
                &clsid,
                &profile,
                HKL(std::ptr::null_mut()),
                TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
            ) {
                Ok(()) => println!("TSF: Japanese IME profile activated"),
                Err(error) => println!("TSF: ActivateProfile failed: {error}"),
            }
        }
    }
}

/// Per-window TSF document context.
pub(crate) struct TsfWindow {
    document_manager: ITfDocumentMgr,
    thread_manager: ITfThreadMgr,
    _context: ITfContext,
    _store: ITextStoreACP,
    _composition_sink: Option<ITfContextOwnerCompositionSink>,
    shared: Arc<Mutex<ImeShared>>,
}

impl TsfWindow {
    /// Makes this document the TSF focus target.
    pub(crate) fn focus(&self) {
        match unsafe { self.thread_manager.SetFocus(&self.document_manager) } {
            Ok(()) => println!("TSF: focus set on document"),
            Err(error) => println!("TSF: focus failed: {error}"),
        }
    }

    /// Mirrors the application's surrounding text into the text store.
    pub(crate) fn set_surrounding_text(&self, text: Option<&str>, selection: Range<usize>) {
        println!(
            "TSF: surrounding text len={} selection={selection:?}",
            text.map_or(0, str::len)
        );
        if let Ok(mut shared) = self.shared.lock() {
            shared.set_surrounding_text(text, selection);
        }
    }

    /// Updates the caret geometry used for IME candidate positioning.
    pub(crate) fn set_caret(&self, x: i32, y: i32, width: i32, height: i32) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.set_caret(x, y, width, height);
        }
    }

    /// Takes pending IME events.
    pub(crate) fn take_events(&self) -> Vec<ImeEvent> {
        self.shared
            .lock()
            .map(|mut shared| shared.drain_events())
            .unwrap_or_default()
    }

    /// Whether the owner composition sink was advised to the context.
    pub(crate) fn has_composition_sink(&self) -> bool {
        self._composition_sink.is_some()
    }
}

impl Drop for TsfWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = self.document_manager.Pop(TF_POPF_ALL);
        }
    }
}

#[implement(ITextStoreACP, ITfContextOwnerCompositionSink)]
struct TsfTextStore {
    shared: Arc<Mutex<ImeShared>>,
}

impl TsfTextStore_Impl {
    fn shared(&self) -> MutexGuard<'_, ImeShared> {
        self.shared.lock().expect("TSF text store poisoned")
    }

    fn composition_text(&self, view: &ITfCompositionView) -> Option<(Range<usize>, String)> {
        unsafe {
            let range: ITfRange = view.GetRange().ok()?;
            let range: ITfRangeACP = range.cast().ok()?;
            let mut start = 0;
            let mut length = 0;
            range.GetExtent(&mut start, &mut length).ok()?;
            let start = start.max(0) as usize;
            let end = (start + length.max(0) as usize).max(start);
            let shared = self.shared();
            Some((start..end, shared.text_range(start..end)))
        }
    }
}

impl ITextStoreACP_Impl for TsfTextStore_Impl {
    fn AdviseSink(
        &self,
        riid: *const GUID,
        punk: Ref<windows::core::IUnknown>,
        _dwmask: u32,
    ) -> WinResult<()> {
        unsafe {
            if riid.is_null() || *riid != ITextStoreACPSink::IID {
                return Err(E_INVALIDARG.into());
            }
        }
        let punk = punk.ok()?;
        let sink: ITextStoreACPSink = punk.cast()?;
        self.shared().sink = Some(sink);
        Ok(())
    }

    fn UnadviseSink(&self, _punk: Ref<windows::core::IUnknown>) -> WinResult<()> {
        self.shared().sink = None;
        Ok(())
    }

    fn RequestLock(&self, dwlockflags: u32) -> WinResult<HRESULT> {
        println!("TSF RequestLock flags={dwlockflags:#x}");
        let sink = self.shared().sink.clone();
        let Some(sink) = sink else {
            return Err(E_UNEXPECTED.into());
        };
        let result = unsafe { sink.OnLockGranted(TEXT_STORE_LOCK_FLAGS(dwlockflags)) };
        Ok(match result {
            Ok(()) => HRESULT(0),
            Err(error) => error.code(),
        })
    }

    fn GetStatus(&self) -> WinResult<TS_STATUS> {
        Ok(TS_STATUS::default())
    }

    fn QueryInsert(
        &self,
        acpteststart: i32,
        acptestend: i32,
        _cch: u32,
        pacpresultstart: *mut i32,
        pacpresultend: *mut i32,
    ) -> WinResult<()> {
        let length = self.shared().text.len() as i32;
        unsafe {
            pacpresultstart.write(acpteststart.clamp(0, length));
            pacpresultend.write(acptestend.clamp(0, length));
        }
        Ok(())
    }

    fn GetSelection(
        &self,
        ulindex: u32,
        ulcount: u32,
        pselection: *mut TS_SELECTION_ACP,
        pcfetched: *mut u32,
    ) -> WinResult<()> {
        println!("TSF GetSelection index={ulindex} count={ulcount}");
        unsafe {
            pcfetched.write(0);
        }
        if ulcount > 0 && (ulindex == 0 || ulindex == TS_DEFAULT_SELECTION) {
            let selection = self.shared().selection.clone();
            unsafe {
                let selection_out = &mut *pselection;
                selection_out.acpStart = selection.start as i32;
                selection_out.acpEnd = selection.end as i32;
                selection_out.style.ase = TS_AE_END;
                selection_out.style.fInterimChar = BOOL(0);
                pcfetched.write(1);
            }
        }
        Ok(())
    }

    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ACP) -> WinResult<()> {
        if ulcount > 0 {
            let selection = unsafe { &*pselection };
            let mut shared = self.shared();
            let length = shared.text.len();
            let start = (selection.acpStart.max(0) as usize).min(length);
            let end = (selection.acpEnd.max(0) as usize).min(length);
            shared.selection = start.min(end)..start.max(end);
            println!("TSF SetSelection: {:?}", shared.selection);
        }
        Ok(())
    }

    fn GetText(
        &self,
        acpstart: i32,
        acpend: i32,
        pchplain: PWSTR,
        cchplainreq: u32,
        pcchplainret: *mut u32,
        prgruninfo: *mut TS_RUNINFO,
        cruninforeq: u32,
        pcruninforet: *mut u32,
        pacpnext: *mut i32,
    ) -> WinResult<()> {
        let shared = self.shared();
        let length = shared.text.len() as i32;
        let start = acpstart.clamp(0, length);
        let end = if acpend == -1 {
            length
        } else {
            acpend.clamp(start, length)
        };
        let count = ((end - start) as u32).min(cchplainreq) as usize;
        unsafe {
            if count > 0 && !pchplain.0.is_null() {
                std::ptr::copy_nonoverlapping(shared.text.as_ptr().add(start as usize), pchplain.0, count);
            }
            pcchplainret.write(count as u32);
            if cruninforeq > 0 && !prgruninfo.is_null() {
                let run = &mut *prgruninfo;
                run.uCount = count as u32;
                run.r#type = TS_RT_PLAIN;
                pcruninforet.write(1);
            }
            pacpnext.write(start + count as i32);
        }
        println!("TSF GetText: {start}..{end} count={count}");
        Ok(())
    }

    fn SetText(
        &self,
        dwflags: u32,
        acpstart: i32,
        acpend: i32,
        pchtext: &PCWSTR,
        cch: u32,
    ) -> WinResult<TS_TEXTCHANGE> {
        let new_text = unsafe { std::slice::from_raw_parts(pchtext.0, cch as usize) }.to_vec();
        let mut shared = self.shared();
        let length = shared.text.len();
        let start = (acpstart.max(0) as usize).min(length);
        let end = (acpend.max(0) as usize).min(length).max(start);
        shared.text.splice(start..end, new_text.iter().copied());
        let new_end = start + new_text.len();
        let written = String::from_utf16_lossy(&new_text);
        println!("TSF SetText flags={dwflags} {start}..{end} -> {new_end} text={written:?}");
        // The IME writes marked text through SetText. Forward it as a preedit
        // so the application can display the composition in place.
        if !written.is_empty() {
            shared.push_event(ImeEvent::preedit(written));
        }
        Ok(TS_TEXTCHANGE {
            acpStart: start as i32,
            acpOldEnd: end as i32,
            acpNewEnd: new_end as i32,
        })
    }

    fn GetFormattedText(&self, _acpstart: i32, _acpend: i32) -> WinResult<IDataObject> {
        Err(E_NOTIMPL.into())
    }

    fn GetEmbedded(
        &self,
        _acppos: i32,
        _rguidservice: *const GUID,
        _riid: *const GUID,
    ) -> WinResult<windows::core::IUnknown> {
        Err(E_NOTIMPL.into())
    }

    fn QueryInsertEmbedded(
        &self,
        _pguidservice: *const GUID,
        _pformatetc: *const windows::Win32::System::Com::FORMATETC,
    ) -> WinResult<BOOL> {
        Ok(BOOL(0))
    }

    fn InsertEmbedded(
        &self,
        _dwflags: u32,
        _acpstart: i32,
        _acpend: i32,
        _pdataobject: Ref<IDataObject>,
    ) -> WinResult<TS_TEXTCHANGE> {
        Err(E_NOTIMPL.into())
    }

    fn InsertTextAtSelection(
        &self,
        dwflags: u32,
        pchtext: &PCWSTR,
        cch: u32,
        pacpstart: *mut i32,
        pacpend: *mut i32,
        pchange: *mut TS_TEXTCHANGE,
    ) -> WinResult<()> {
        let text = unsafe { std::slice::from_raw_parts(pchtext.0, cch as usize) }.to_vec();
        let mut shared = self.shared();
        let start = shared.selection.start;
        let end = shared.selection.end;
        if dwflags & 0x8000_0000 != 0 {
            // TS_IAS_QUERYONLY
            unsafe {
                if !pacpstart.is_null() {
                    pacpstart.write(start as i32);
                }
                if !pacpend.is_null() {
                    pacpend.write((start + text.len()) as i32);
                }
            }
            return Ok(());
        }

        shared.text.splice(start..end, text.iter().copied());
        let new_end = start + text.len();
        shared.selection = new_end..new_end;
        let committed = String::from_utf16_lossy(&text);
        // During an active composition the final text is committed by
        // OnEndComposition; emitting it here as well would insert it twice.
        if shared.composition.is_none() {
            shared.push_event(ImeEvent::Commit(committed.clone()));
        }
        println!("TSF InsertTextAtSelection: {start}..{end} -> {new_end} text={committed:?}");
        unsafe {
            if !pacpstart.is_null() {
                pacpstart.write(start as i32);
            }
            if !pacpend.is_null() {
                pacpend.write(new_end as i32);
            }
            if !pchange.is_null() {
                pchange.write(TS_TEXTCHANGE {
                    acpStart: start as i32,
                    acpOldEnd: end as i32,
                    acpNewEnd: new_end as i32,
                });
            }
        }
        Ok(())
    }

    fn InsertEmbeddedAtSelection(
        &self,
        _dwflags: u32,
        _pdataobject: Ref<IDataObject>,
        _pacpstart: *mut i32,
        _pacpend: *mut i32,
        _pchange: *mut TS_TEXTCHANGE,
    ) -> WinResult<()> {
        Err(E_NOTIMPL.into())
    }

    fn RequestSupportedAttrs(
        &self,
        _dwflags: u32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
    ) -> WinResult<()> {
        Ok(())
    }

    fn RequestAttrsAtPosition(
        &self,
        _acppos: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
    ) -> WinResult<()> {
        Ok(())
    }

    fn RequestAttrsTransitioningAtPosition(
        &self,
        _acppos: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
    ) -> WinResult<()> {
        Err(E_NOTIMPL.into())
    }

    fn FindNextAttrTransition(
        &self,
        _acpstart: i32,
        _acphalt: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
        pacpnext: *mut i32,
        pffound: *mut BOOL,
        plfoundoffset: *mut i32,
    ) -> WinResult<()> {
        unsafe {
            pacpnext.write(0);
            pffound.write(BOOL(0));
            plfoundoffset.write(0);
        }
        Ok(())
    }

    fn RetrieveRequestedAttrs(
        &self,
        _ulcount: u32,
        _paattrvals: *mut windows::Win32::UI::TextServices::TS_ATTRVAL,
        pcfetched: *mut u32,
    ) -> WinResult<()> {
        unsafe {
            pcfetched.write(0);
        }
        Ok(())
    }

    fn GetEndACP(&self) -> WinResult<i32> {
        Ok(self.shared().text.len() as i32)
    }

    fn GetActiveView(&self) -> WinResult<u32> {
        Ok(0)
    }

    fn GetACPFromPoint(
        &self,
        _vcview: u32,
        _ptscreen: *const POINT,
        _dwflags: u32,
    ) -> WinResult<i32> {
        Err(E_NOTIMPL.into())
    }

    fn GetTextExt(
        &self,
        _vcview: u32,
        _acpstart: i32,
        _acpend: i32,
        prc: *mut RECT,
        pfclipped: *mut BOOL,
    ) -> WinResult<()> {
        println!("TSF GetTextExt {_acpstart}..{_acpend}");
        let shared = self.shared();
        let mut rect = shared.caret;
        unsafe {
            let _ = ClientToScreen(shared.hwnd, &mut rect as *mut RECT as *mut POINT);
            prc.write(rect);
            pfclipped.write(BOOL(0));
        }
        Ok(())
    }

    fn GetScreenExt(&self, _vcview: u32) -> WinResult<RECT> {
        let shared = self.shared();
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(shared.hwnd, &mut rect);
            let _ = ClientToScreen(shared.hwnd, &mut rect as *mut RECT as *mut POINT);
            let mut bottom_right = POINT {
                x: rect.right,
                y: rect.bottom,
            };
            let _ = ClientToScreen(shared.hwnd, &mut bottom_right);
            rect.right = bottom_right.x;
            rect.bottom = bottom_right.y;
        }
        Ok(rect)
    }

    fn GetWnd(&self, _vcview: u32) -> WinResult<HWND> {
        Ok(self.shared().hwnd)
    }
}

impl ITfContextOwnerCompositionSink_Impl for TsfTextStore_Impl {
    fn OnStartComposition(&self, pcomposition: Ref<ITfCompositionView>) -> WinResult<BOOL> {
        let Some(view) = pcomposition.as_ref() else {
            return Ok(BOOL(0));
        };
        if let Some((range, text)) = self.composition_text(view) {
            println!("TSF composition start {range:?} {text:?}");
            let mut shared = self.shared();
            shared.composition = Some(range);
            shared.push_event(ImeEvent::preedit(text));
        }
        Ok(BOOL(1))
    }

    fn OnUpdateComposition(
        &self,
        pcomposition: Ref<ITfCompositionView>,
        _prangenew: Ref<ITfRange>,
    ) -> WinResult<()> {
        let Some(view) = pcomposition.as_ref() else {
            return Ok(());
        };
        if let Some((range, text)) = self.composition_text(view) {
            println!("TSF composition update {range:?} {text:?}");
            let mut shared = self.shared();
            shared.composition = Some(range);
            shared.push_event(ImeEvent::preedit(text));
        }
        Ok(())
    }

    fn OnEndComposition(&self, pcomposition: Ref<ITfCompositionView>) -> WinResult<()> {
        let Some(view) = pcomposition.as_ref() else {
            return Ok(());
        };
        if let Some((range, text)) = self.composition_text(view) {
            println!("TSF composition end {range:?} {text:?}");
            let mut shared = self.shared();
            shared.composition = None;
            if text.is_empty() {
                shared.push_event(ImeEvent::Cancel);
            } else {
                shared.push_event(ImeEvent::Commit(text));
            }
        }
        Ok(())
    }
}
