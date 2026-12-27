//! La fenêtre du plugin : la même page que l'application, dans la fenêtre du logiciel. Windows seulement, avec le WebView2 du système.
use crate::{pont::Pont, vst::Lien}; use std::sync::Arc; use vst3::Steinberg::IPlugView;
#[cfg(not(windows))] pub fn vue(_p: Arc<Pont>, _l: Arc<Lien>) -> *mut IPlugView { std::ptr::null_mut() }
#[cfg(windows)] pub use w::vue;
include!(concat!(env!("OUT_DIR"), "/page.rs"));
/// Un fichier de la page, avec son type.
pub fn fichier(chemin: &str) -> Option<(&'static [u8], &'static str)> { let c = chemin.trim_start_matches('/'); let c = if c.is_empty() { "plugin.html" } else { c }; let f = PAGE.iter().find(|x| x.0 == c)?; Some((f.1, match c.rsplit('.').next().unwrap_or("") { "html" => "text/html; charset=utf-8", "js" => "text/javascript", "css" => "text/css", "webp" => "image/webp", "png" => "image/png", "svg" => "image/svg+xml", "woff2" => "font/woff2", "json" => "application/json", "wasm" => "application/wasm", _ => "application/octet-stream" })) }
#[cfg(windows)] mod w {
    #![allow(non_snake_case)]
    use super::*; use std::{borrow::Cow, cell::{Cell, RefCell}, ffi::c_void, num::NonZeroIsize, path::PathBuf, ptr::null_mut, rc::Rc}; use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle}; use vst3::{Class, ComPtr, ComRef, ComWrapper, Steinberg::*}; use windows::Win32::{Foundation::HWND, UI::HiDpi::GetDpiForWindow}; use wry::{dpi::{PhysicalPosition, PhysicalSize}, http::Response, NewWindowResponse, Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};
    const BASE: (f64, f64) = (1080.0, 480.0); const MINI: (i32, i32) = (780, 400);
    struct Parent(NonZeroIsize); impl HasWindowHandle for Parent { fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> { Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0))) }) } }
    struct Vue { p: Arc<Pont>, l: Arc<Lien>, w: Rc<RefCell<Option<WebView>>>, cx: RefCell<Option<WebContext>>, cadre: RefCell<Option<ComPtr<IPlugFrame>>>, t: Cell<(i32, i32)>, ech: Cell<f64>, /** La vue elle-même, à donner au logiciel pour demander une autre taille. */ moi: Cell<*mut IPlugView> }
    impl Class for Vue { type Interfaces = (IPlugView, IPlugViewContentScaleSupport); }
    pub fn vue(p: Arc<Pont>, l: Arc<Lien>) -> *mut IPlugView { let v = ComWrapper::new(Vue { p, l, w: Rc::new(RefCell::new(None)), cx: RefCell::new(None), cadre: RefCell::new(None), t: Cell::new((BASE.0 as i32, BASE.1 as i32)), ech: Cell::new(1.0), moi: Cell::new(null_mut()) }); let q = v.to_com_ptr::<IPlugView>().map_or(null_mut(), |v| v.into_raw()); v.moi.set(q); q }
    /// Ceux de wry, plus le port de contrôle des essais automatiques (tools/essai-plugin.mjs) : sur cette machine seulement, et jamais sans la variable.
    fn args() -> String { let mut a = String::from("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"); if let Some(p) = std::env::var("NEWLABS_ESSAI_PORT").ok().and_then(|p| p.parse::<u16>().ok()) { a += &format!(" --remote-debugging-port={p}"); } a }
    impl Vue {
        fn zone(&self) -> Rect { let (w, h) = self.t.get(); Rect { position: PhysicalPosition::new(0, 0).into(), size: PhysicalSize::new(w.max(1) as u32, h.max(1) as u32).into() } }
        fn echelle(&self, e: f64) { let e = e.clamp(1.0, 4.0); if (e - self.ech.get()).abs() < 0.01 { return; } let k = e / self.ech.get(); self.ech.set(e); let (w, h) = self.t.get(); self.t.set(((w as f64 * k) as i32, (h as f64 * k) as i32)); }
        fn ouvre(&self, parent: *mut c_void) -> Result<(), String> {
            let h = Parent(NonZeroIsize::new(parent as isize).ok_or("fenêtre absente")?); let d = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("NewLabs").join("plugin")); let mut cx = WebContext::new(d); let (p, l, w) = (self.p.clone(), self.l.clone(), Rc::downgrade(&self.w));
            let v = WebViewBuilder::new_with_web_context(&mut cx).with_bounds(self.zone()).with_background_color((14, 15, 26, 255)).with_https_scheme(true).with_additional_browser_args(args()).with_browser_accelerator_keys(false).with_default_context_menus(false)
                .with_custom_protocol("newlabs".into(), |_i, q| { let (c, t, b): (u16, &str, Cow<'static, [u8]>) = match fichier(q.uri().path()) { Some((b, t)) => (200, t, Cow::Borrowed(b)), None => (404, "text/plain", Cow::Borrowed(&b"absent"[..])) }; Response::builder().status(c).header("content-type", t).header("content-security-policy", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' blob:; worker-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' data: blob: https:").body(b).unwrap() })
                // La page parle, le plugin répond aussitôt : pas de minuterie à lui.
                .with_ipc_handler(move |q| { /* après un clic, le clavier retourne au logiciel : sa barre d'espace lance toujours la lecture */ if q.body() == r#"{"o":"rend"}"# { if let Some(w) = w.upgrade() { if let Ok(w) = w.try_borrow() { if let Some(w) = w.as_ref() { let _ = w.focus_parent(); } } } return; } let o = p.recoit(q.body(), &*l); if o.is_empty() { return; } if let Some(w) = w.upgrade() { if let Ok(w) = w.try_borrow() { if let Some(w) = w.as_ref() { let _ = w.evaluate_script(&format!("window.nlRecoit&&nlRecoit({})", serde_json::Value::Array(o))); } } } })
                .with_navigation_handler(|u| u.starts_with("https://newlabs.localhost/") || u.starts_with("newlabs://")).with_new_window_req_handler(|_, _| NewWindowResponse::Deny).with_url("newlabs://localhost/plugin.html").build_as_child(&h).map_err(|e| e.to_string())?;
            *self.w.borrow_mut() = Some(v); *self.cx.borrow_mut() = Some(cx); Ok(())
        }
    }
    impl IPlugViewTrait for Vue {
        unsafe fn isPlatformTypeSupported(&self, t: FIDString) -> tresult { if !t.is_null() && std::ffi::CStr::from_ptr(t).to_bytes() == b"HWND" { kResultOk } else { kResultFalse } }
        unsafe fn attached(&self, p: *mut c_void, t: FIDString) -> tresult { if self.isPlatformTypeSupported(t) != kResultOk || p.is_null() { return kResultFalse; } let avant = self.t.get(); self.echelle(GetDpiForWindow(HWND(p)).max(96) as f64 / 96.0); if self.t.get() != avant { let c = self.cadre.borrow().clone(); if let Some(c) = c { let v = self.moi.get(); let mut r = ViewRect { left: 0, top: 0, right: self.t.get().0, bottom: self.t.get().1 }; c.resizeView(v, &mut r); } } match self.ouvre(p) { Ok(()) => kResultOk, Err(e) => { eprintln!("NewLabs : {e}"); kResultFalse } } }
        unsafe fn removed(&self) -> tresult { self.w.borrow_mut().take(); self.cx.borrow_mut().take(); kResultOk } unsafe fn onWheel(&self, _d: f32) -> tresult { kResultFalse } unsafe fn onKeyDown(&self, _k: char16, _c: int16, _m: int16) -> tresult { kResultFalse } unsafe fn onKeyUp(&self, _k: char16, _c: int16, _m: int16) -> tresult { kResultFalse }
        unsafe fn getSize(&self, s: *mut ViewRect) -> tresult { let (w, h) = self.t.get(); *s = ViewRect { left: 0, top: 0, right: w, bottom: h }; kResultOk } unsafe fn onSize(&self, s: *mut ViewRect) -> tresult { let r = &*s; self.t.set((r.right - r.left, r.bottom - r.top)); if let Ok(w) = self.w.try_borrow() { if let Some(w) = w.as_ref() { let _ = w.set_bounds(self.zone()); } } kResultOk }
        unsafe fn onFocus(&self, _s: TBool) -> tresult { kResultOk } unsafe fn setFrame(&self, f: *mut IPlugFrame) -> tresult { *self.cadre.borrow_mut() = ComRef::from_raw(f).map(|f| f.to_com_ptr()); kResultOk } unsafe fn canResize(&self) -> tresult { kResultTrue }
        unsafe fn checkSizeConstraint(&self, r: *mut ViewRect) -> tresult { let r = &mut *r; let e = self.ech.get(); r.right = r.right.max(r.left + (MINI.0 as f64 * e) as i32); r.bottom = r.bottom.max(r.top + (MINI.1 as f64 * e) as i32); kResultTrue }
    }
    impl IPlugViewContentScaleSupportTrait for Vue { unsafe fn setContentScaleFactor(&self, f: f32) -> tresult { self.echelle(f as f64); kResultOk } }
}
