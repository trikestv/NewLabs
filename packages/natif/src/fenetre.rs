//! Fenêtre d'un plugin sous Windows. Tout se passe sur le fil principal, celui qui distribue les messages.
use crate::vst::Instance; use std::{cell::{Cell, RefCell}, collections::HashMap, ffi::c_void}; use vst3::{Class, ComPtr, ComWrapper, Steinberg::{*, IPlugViewContentScaleSupportTrait, IPlugFrameTrait, IPlugViewTrait, Vst::IEditControllerTrait}};
use windows::{core::{w, HSTRING, PCWSTR}, Win32::{Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM}, Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH}, System::LibraryLoader::GetModuleHandleW, UI::{HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow}, WindowsAndMessaging::*}}};
thread_local! { static F: RefCell<HashMap<u32, Fenetre>> = RefCell::new(HashMap::new()); }
struct Cadre { h: Cell<HWND>, v: Cell<*mut IPlugView>, dedans: Cell<bool> } impl Class for Cadre { type Interfaces = (IPlugFrame,); }
impl IPlugFrameTrait for Cadre { unsafe fn resizeView(&self, _v: *mut IPlugView, r: *mut ViewRect) -> tresult { if r.is_null() || self.dedans.get() { return kResultFalse; } self.dedans.set(true); let mut r = *r; taille(self.h.get(), r.right - r.left, r.bottom - r.top); if let Some(v) = vst3::ComRef::from_raw(self.v.get()) { v.onSize(&mut r); } self.dedans.set(false); kResultOk } }
struct Fenetre { h: HWND, v: ComPtr<IPlugView>, _c: ComWrapper<Cadre> }
impl Drop for Fenetre { fn drop(&mut self) { unsafe { self.v.setFrame(std::ptr::null_mut()); self.v.removed(); SetWindowLongPtrW(self.h, GWLP_USERDATA, 0); let _ = DestroyWindow(self.h); } } }
/// Donne à la fenêtre la place exacte que demande le plugin, bords compris.
unsafe fn taille(h: HWND, l: i32, t: i32) { let mut r = RECT { left: 0, top: 0, right: l, bottom: t }; let _ = AdjustWindowRectExForDpi(&mut r, WINDOW_STYLE(GetWindowLongPtrW(h, GWL_STYLE) as u32), false, WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32), GetDpiForWindow(h)); let _ = SetWindowPos(h, None, 0, 0, r.right - r.left, r.bottom - r.top, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE); }
unsafe extern "system" fn messages(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let n = GetWindowLongPtrW(h, GWLP_USERDATA) as u32; match m {
        WM_CLOSE if n != 0 => { ferme(n); LRESULT(0) }
        WM_SIZE if n != 0 => { let v = F.with(|f| f.try_borrow().ok().and_then(|f| f.get(&n).map(|x| (x.v.clone(), x._c.dedans.get())))); if let Some((v, false)) = v { if v.canResize() == kResultOk { let mut r = ViewRect { left: 0, top: 0, right: (l.0 & 0xffff) as i32, bottom: ((l.0 >> 16) & 0xffff) as i32 }; if r.right > 0 && r.bottom > 0 { v.checkSizeConstraint(&mut r); v.onSize(&mut r); } } } LRESULT(0) }
        _ => DefWindowProcW(h, m, w, l),
    }
}
/// Ouvre la fenêtre du plugin, ou la ramène devant si elle l'est déjà.
pub fn ouvre(n: u32, i: &Instance, parent: isize, titre: &str) -> Result<(), String> { unsafe {
    if let Some(h) = F.with(|f| f.borrow().get(&n).map(|x| x.h)) { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); return Ok(()); }
    let non = "Ce plugin n’a pas de fenêtre : règle-le ici."; let v = ComPtr::from_raw(i.commande().ok_or(non)?.createView(c"editor".as_ptr())).ok_or(non)?; if v.isPlatformTypeSupported(kPlatformTypeHWND) != kResultOk { return Err(non.into()); }
    let e = |x: windows::core::Error| x.message().to_string(); let m = GetModuleHandleW(None).map_err(e)?; let c = WNDCLASSW { lpfnWndProc: Some(messages), hInstance: m.into(), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hIcon: LoadIconW(Some(m.into()), PCWSTR(32512 as *const u16)).unwrap_or_default(), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), lpszClassName: w!("NewLabsPlugin"), ..Default::default() }; RegisterClassW(&c);
    let grand = v.canResize() == kResultOk; let st = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | if grand { WS_THICKFRAME | WS_MAXIMIZEBOX } else { WINDOW_STYLE(0) }; let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("NewLabsPlugin"), &HSTRING::from(titre), st, CW_USEDEFAULT, CW_USEDEFAULT, 400, 300, (parent != 0).then_some(HWND(parent as *mut c_void)), None, Some(m.into()), None).map_err(e)?;
    let cadre = ComWrapper::new(Cadre { h: Cell::new(h), v: Cell::new(v.as_ptr()), dedans: Cell::new(false) }); v.setFrame(cadre.to_com_ptr::<IPlugFrame>().unwrap().as_ptr()); if let Some(s) = v.cast::<IPlugViewContentScaleSupport>() { s.setContentScaleFactor(GetDpiForWindow(h) as f32 / 96.0); }
    let mut r = ViewRect { left: 0, top: 0, right: 400, bottom: 300 }; v.getSize(&mut r); taille(h, (r.right - r.left).clamp(80, 8000), (r.bottom - r.top).clamp(40, 8000)); if v.attached(h.0, kPlatformTypeHWND) != kResultOk { v.setFrame(std::ptr::null_mut()); let _ = DestroyWindow(h); return Err("La fenêtre de ce plugin ne s’ouvre pas.".into()); }
    SetWindowLongPtrW(h, GWLP_USERDATA, n as isize); F.with(|f| f.borrow_mut().insert(n, Fenetre { h, v, _c: cadre })); let _ = ShowWindow(h, SW_SHOW); Ok(())
} }
pub fn ferme(n: u32) { let x = F.with(|f| f.borrow_mut().remove(&n)); drop(x); }
pub fn ferme_tout() { let x = F.with(|f| std::mem::take(&mut *f.borrow_mut())); drop(x); }
pub fn ouverte(n: u32) -> bool { F.with(|f| f.borrow().contains_key(&n)) }
/// Taille intérieure de la fenêtre, pour les essais.
pub fn mesure(n: u32) -> Option<(i32, i32)> { F.with(|f| f.borrow().get(&n).map(|x| unsafe { let mut r = RECT::default(); let _ = GetClientRect(x.h, &mut r); (r.right, r.bottom) })) }
