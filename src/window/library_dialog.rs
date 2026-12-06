//! The Move to library dialog (F33): asks for a name and a shelf for a tab's
//! note. It is modal, with its own message loop, and returns the answer to
//! `window::move_to_library`, which does the move.
//!
//! New shelves made in the dialog stay in memory until OK. Then only the ones
//! on the path to the chosen shelf are written, so Cancel leaves no empty shelf.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, GetSysColorBrush};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    NMHDR, NMTVDISPINFOW, TVE_EXPAND, TVGN_CARET, TVI_LAST, TVI_ROOT, TVINSERTSTRUCTW, TVINSERTSTRUCTW_0,
    TVIF_PARAM, TVIF_TEXT, TVITEMW, TVM_EDITLABELW, TVM_EXPAND, TVM_GETEDITCONTROL, TVM_GETITEMW,
    TVM_GETNEXTITEM, TVM_INSERTITEMW, TVM_SELECTITEM, TVN_BEGINLABELEDITW, TVN_ENDLABELEDITW, TVS_EDITLABELS,
    TVS_HASBUTTONS, TVS_HASLINES, TVS_LINESATROOT, TVS_SHOWSELALWAYS, WC_TREEVIEWW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, ES_AUTOHSCROLL,
    GetMessageW, GetWindowTextW, HMENU, IDC_ARROW, IsDialogMessageW, KillTimer, LoadCursorW, MSG, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowTextW, ShowWindow, SW_SHOW,
    TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_NOTIFY, WM_SETFONT,
    WM_TIMER, WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE,
};
use windows::core::{PCWSTR, PWSTR, w};
use zeroize::Zeroize;

use super::*;
use crate::vault::{LibraryEntry, Shelf};

const ID_NAME: i32 = 101;
const ID_TREE: i32 = 102;
const ID_NEW_SHELF: i32 = 103;
const ID_MESSAGE: i32 = 104;
const ID_OK: i32 = 1;
const ID_CANCEL: i32 = 2;
const TIMER_LOCKED: usize = 1;
const EM_LIMITTEXT: u32 = 0x00C5;
/// A note or shelf name stops here, so the tree and the panel never hold a wall of text.
const NAME_MAX: usize = 120;

/// What the dialog hands back: the note's library name and its shelf.
pub(super) struct Pick {
    pub name: String,
    pub shelf: Option<String>,
}

/// One row of the shelf tree. Node 0 is the library's top.
struct Node {
    /// The shelf's id. None for the top, and for a shelf not yet written.
    id: Option<String>,
    name: String,
    parent: Option<usize>,
    item: isize,
}

struct State {
    tree: HWND,
    name: HWND,
    message: HWND,
    nodes: Vec<Node>,
    library: Vec<LibraryEntry>,
    answer: Option<Pick>,
    done: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

/// True when `name` is already used by a note on `shelf`. Names compare without
/// regard to case, and without the spaces at either end.
pub(crate) fn name_taken(library: &[LibraryEntry], shelf: Option<&str>, name: &str) -> bool {
    let wanted = name.trim().to_lowercase();
    library
        .iter()
        .any(|e| e.shelf.as_deref() == shelf && e.name.trim().to_lowercase() == wanted)
}

/// The shelves in tree order: each shelf's children follow it, and siblings
/// sort by name without regard to case. Returns (index into `shelves`, depth).
pub(crate) fn tree_order(shelves: &[Shelf]) -> Vec<(usize, usize)> {
    fn walk(shelves: &[Shelf], parent: Option<&str>, depth: usize, out: &mut Vec<(usize, usize)>) {
        let mut kids: Vec<usize> = (0..shelves.len())
            .filter(|&i| shelves[i].parent.as_deref() == parent)
            .collect();
        kids.sort_by_key(|&i| shelves[i].name.to_lowercase());
        for i in kids {
            out.push((i, depth));
            if depth < 64 {
                walk(shelves, Some(&shelves[i].id), depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(shelves, None, 0, &mut out);
    out
}

/// Asks where to put a note away. None means Cancel, or the vault locked.
pub(super) fn ask(owner: HWND, was: Option<crate::vault::Placement>) -> Option<Pick> {
    let (shelves, library, last) = with_app(|app| {
        let v = app.vault.as_ref()?;
        Some((v.shelves().to_vec(), v.library().to_vec(), v.last_shelf().map(str::to_string)))
    })
    .flatten()?;
    let dpi = dpi_of(owner);
    let s = |px: i32| scale(px, dpi);
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(dialog_proc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            lpszClassName: w!("Hushpad.LibraryDialog"),
            ..Default::default()
        };
        // A second call fails with "class exists", which is fine.
        RegisterClassExW(&class);

        // Centered over the owner.
        let mut rc = windows::Win32::Foundation::RECT::default();
        let _ = GetWindowRect(owner, &mut rc);
        let (w_px, h_px) = (s(400), s(470));
        let x = rc.left + ((rc.right - rc.left) - w_px) / 2;
        let y = rc.top + ((rc.bottom - rc.top) - h_px) / 2;
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            w!("Hushpad.LibraryDialog"),
            w!("Move to library"),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x.max(0),
            y.max(0),
            w_px,
            h_px,
            Some(owner),
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        apply_capture_to(hwnd);
        let font = H.with(|h| h.ui_font.get());
        let child = |class: PCWSTR, text: PCWSTR, style: u32, id: i32, r: [i32; 4]| {
            let c = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                text,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(style),
                s(r[0]),
                s(r[1]),
                s(r[2]),
                s(r[3]),
                Some(hwnd),
                Some(HMENU(id as isize as *mut _)),
                Some(instance.into()),
                None,
            )
            .unwrap_or_default();
            SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            c
        };
        let tab = WS_TABSTOP.0;
        child(w!("STATIC"), w!("Name"), 0, 0, [16, 12, 360, 18]);
        let name = child(w!("EDIT"), w!(""), WS_BORDER.0 | tab | ES_AUTOHSCROLL as u32, ID_NAME, [16, 32, 368, 26]);
        SendMessageW(name, EM_LIMITTEXT, Some(WPARAM(NAME_MAX)), None);
        child(w!("STATIC"), w!("Shelf"), 0, 0, [16, 70, 360, 18]);
        let tree_style = WS_BORDER.0
            | tab
            | TVS_HASLINES
            | TVS_LINESATROOT
            | TVS_HASBUTTONS
            | TVS_SHOWSELALWAYS
            | TVS_EDITLABELS;
        let tree = child(WC_TREEVIEWW, w!(""), tree_style, ID_TREE, [16, 90, 368, 230]);
        child(w!("BUTTON"), w!("New shelf"), tab | BS_PUSHBUTTON as u32, ID_NEW_SHELF, [16, 330, 110, 28]);
        let message = child(w!("STATIC"), w!(""), 0, ID_MESSAGE, [16, 368, 368, 36]);
        child(w!("BUTTON"), w!("OK"), tab | BS_DEFPUSHBUTTON as u32, ID_OK, [208, 418, 84, 30]);
        child(w!("BUTTON"), w!("Cancel"), tab | BS_PUSHBUTTON as u32, ID_CANCEL, [300, 418, 84, 30]);

        let mut state = State {
            tree,
            name,
            message,
            nodes: Vec::new(),
            library,
            answer: None,
            done: false,
        };
        // A note that came out of the library offers its old shelf and name, when the shelf is still there.
        let old_shelf = was.as_ref().and_then(|p| p.shelf.clone()).filter(|id| shelves.iter().any(|s| s.id == *id));
        let start = if was.is_some() { old_shelf.or(last) } else { last };
        fill_tree(&mut state, &shelves, start.as_deref());
        if let Some(p) = &was {
            let wide: Vec<u16> = p.name.encode_utf16().chain(Some(0)).collect();
            let _ = SetWindowTextW(name, PCWSTR(wide.as_ptr()));
        }
        STATE.with(|st| *st.borrow_mut() = Some(state));

        let _ = EnableWindow(owner, false);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(name));
        SetTimer(Some(hwnd), TIMER_LOCKED, 1000, None);

        let mut msg = MSG::default();
        loop {
            if with_state(|st| st.done).unwrap_or(true) {
                break;
            }
            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                // WM_QUIT belongs to the main loop. Hand it back.
                PostQuitMessage(msg.wParam.0 as i32);
                break;
            }
            // A tree label being edited needs Enter and Esc for itself.
            let editing = SendMessageW(tree, TVM_GETEDITCONTROL, None, None).0 != 0;
            if editing || !IsDialogMessageW(hwnd, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let _ = KillTimer(Some(hwnd), TIMER_LOCKED);
        let _ = EnableWindow(owner, true);
        let _ = DestroyWindow(hwnd);
        let _ = SetForegroundWindow(owner);
    }
    let state = STATE.with(|st| st.borrow_mut().take())?;
    let mut answer = state.answer;
    for node in state.nodes {
        let mut name = node.name;
        name.zeroize();
    }
    answer.take()
}

/// Builds the tree and selects the shelf used last, or the top.
unsafe fn fill_tree(st: &mut State, shelves: &[Shelf], last: Option<&str>) {
    unsafe {
        add_node(st, None, None, "Library");
        for (i, _) in tree_order(shelves) {
            let parent = match &shelves[i].parent {
                Some(p) => st.nodes.iter().position(|n| n.id.as_deref() == Some(p.as_str())),
                None => Some(0),
            };
            add_node(st, parent, Some(shelves[i].id.clone()), &shelves[i].name);
        }
        let pick = last
            .and_then(|l| st.nodes.iter().position(|n| n.id.as_deref() == Some(l)))
            .unwrap_or(0);
        select(st, pick);
    }
}

/// Adds a row under node `parent` and returns its index in `st.nodes`.
unsafe fn add_node(st: &mut State, parent: Option<usize>, id: Option<String>, name: &str) -> usize {
    unsafe {
        let index = st.nodes.len();
        let mut text: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let parent_item = parent.map_or(TVI_ROOT, |p| windows::Win32::UI::Controls::HTREEITEM(st.nodes[p].item));
        let insert = TVINSERTSTRUCTW {
            hParent: parent_item,
            hInsertAfter: TVI_LAST,
            Anonymous: TVINSERTSTRUCTW_0 {
                item: TVITEMW {
                    mask: TVIF_TEXT | TVIF_PARAM,
                    pszText: PWSTR(text.as_mut_ptr()),
                    lParam: LPARAM(index as isize),
                    ..Default::default()
                },
            },
        };
        let item = SendMessageW(st.tree, TVM_INSERTITEMW, None, Some(LPARAM(&insert as *const _ as isize))).0;
        text.zeroize();
        st.nodes.push(Node {
            id,
            name: name.to_string(),
            parent,
            item,
        });
        // Show the parent open, so a new shelf is visible.
        if let Some(p) = parent {
            SendMessageW(st.tree, TVM_EXPAND, Some(WPARAM(TVE_EXPAND.0 as usize)), Some(LPARAM(st.nodes[p].item)));
        }
        index
    }
}

unsafe fn select(st: &State, node: usize) {
    unsafe {
        SendMessageW(
            st.tree,
            TVM_SELECTITEM,
            Some(WPARAM(TVGN_CARET as usize)),
            Some(LPARAM(st.nodes[node].item)),
        );
    }
}

/// The node under the tree's selection.
unsafe fn selected(st: &State) -> usize {
    unsafe {
        let item = SendMessageW(st.tree, TVM_GETNEXTITEM, Some(WPARAM(TVGN_CARET as usize)), None).0;
        node_of(st, item).unwrap_or(0)
    }
}

unsafe fn node_of(st: &State, item: isize) -> Option<usize> {
    unsafe {
        let mut it = TVITEMW {
            mask: TVIF_PARAM,
            hItem: windows::Win32::UI::Controls::HTREEITEM(item),
            ..Default::default()
        };
        SendMessageW(st.tree, TVM_GETITEMW, None, Some(LPARAM(&mut it as *mut _ as isize)));
        let n = it.lParam.0 as usize;
        (n < st.nodes.len()).then_some(n)
    }
}

fn set_message(st: &State, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = SetWindowTextW(st.message, PCWSTR(wide.as_ptr()));
    }
}

fn typed_name(st: &State) -> String {
    let mut buf = [0u16; NAME_MAX + 2];
    let n = unsafe { GetWindowTextW(st.name, &mut buf) } as usize;
    let text = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
    buf.zeroize();
    text.trim().to_string()
}

fn finish(st: &mut State, answer: Option<Pick>) {
    st.answer = answer;
    st.done = true;
}

/// OK was pressed: check the name, write the new shelves on the chosen path,
/// and give the answer back. Any problem leaves the dialog open with a message.
unsafe fn accept(st: &mut State) {
    unsafe {
        let name = typed_name(st);
        if name.is_empty() {
            set_message(st, "Type a name for the note.");
            let _ = SetFocus(Some(st.name));
            return;
        }
        let chosen = selected(st);
        // Shelf ids along the path from the top to the chosen shelf.
        let mut path = Vec::new();
        let mut at = Some(chosen);
        while let Some(n) = at {
            if n != 0 {
                path.push(n);
            }
            at = st.nodes[n].parent;
        }
        path.reverse();
        // A shelf not written yet holds no notes, so only written ones can clash.
        let shelf_now = st.nodes[chosen].id.clone();
        if name_taken(&st.library, shelf_now.as_deref(), &name) {
            set_message(st, "That name is already used on this shelf. Pick another name or shelf.");
            let _ = SetFocus(Some(st.name));
            return;
        }
        for n in path {
            if st.nodes[n].id.is_some() {
                continue;
            }
            let parent = st.nodes[n].parent.and_then(|p| st.nodes[p].id.clone());
            let shelf_name = st.nodes[n].name.clone();
            let made = with_app(|app| app.vault.as_mut().map(|v| v.add_shelf(&shelf_name, parent.as_deref()))).flatten();
            match made {
                Some(Ok(id)) => st.nodes[n].id = Some(id),
                Some(Err(e)) => {
                    set_message(st, &format!("The library couldn't be saved: {e}. Nothing was moved."));
                    return;
                }
                None => {
                    finish(st, None);
                    return;
                }
            }
        }
        let shelf = st.nodes[chosen].id.clone();
        finish(st, Some(Pick { name, shelf }));
    }
}

/// New shelf: adds a row inside the selected one and opens its name for typing.
unsafe fn new_shelf(st: &mut State) {
    unsafe {
        let parent = selected(st);
        let node = add_node(st, Some(parent), None, "New shelf");
        select(st, node);
        let _ = SetFocus(Some(st.tree));
        SendMessageW(st.tree, TVM_EDITLABELW, None, Some(LPARAM(st.nodes[node].item)));
    }
}

unsafe fn notify(st: &mut State, lparam: LPARAM) -> LRESULT {
    unsafe {
        let hdr = &*(lparam.0 as *const NMHDR);
        if hdr.idFrom != ID_TREE as usize {
            return LRESULT(0);
        }
        let info = &*(lparam.0 as *const NMTVDISPINFOW);
        match hdr.code {
            // Only a shelf made here can be renamed here.
            TVN_BEGINLABELEDITW => {
                let pending = node_of(st, info.item.hItem.0).is_some_and(|n| n != 0 && st.nodes[n].id.is_none());
                LRESULT(if pending { 0 } else { 1 })
            }
            TVN_ENDLABELEDITW => {
                if info.item.pszText.is_null() {
                    return LRESULT(0);
                }
                let text = info.item.pszText.to_string().unwrap_or_default();
                let text = text.trim();
                if text.is_empty() {
                    return LRESULT(0);
                }
                if let Some(n) = node_of(st, info.item.hItem.0) {
                    st.nodes[n].name = text.to_string();
                }
                LRESULT(1)
            }
            _ => LRESULT(0),
        }
    }
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                // The tree's label editor has control id 1, so its EN_CHANGE and
                // EN_UPDATE arrive looking like OK. Only a click or Enter (code 0) counts.
                if (wparam.0 >> 16) & 0xFFFF != 0 {
                    return LRESULT(0);
                }
                let id = (wparam.0 & 0xFFFF) as i32;
                with_state(|st| match id {
                    ID_OK => accept(st),
                    ID_CANCEL => finish(st, None),
                    ID_NEW_SHELF => new_shelf(st),
                    _ => {}
                });
                LRESULT(0)
            }
            WM_NOTIFY => with_state(|st| notify(st, lparam)).unwrap_or(LRESULT(0)),
            WM_CLOSE => {
                with_state(|st| finish(st, None));
                LRESULT(0)
            }
            WM_TIMER => {
                // Locking while the dialog is open closes it.
                if with_app(|app| app.vault.is_none()) == Some(true) {
                    with_state(|st| finish(st, None));
                }
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, shelf: Option<&str>) -> LibraryEntry {
        LibraryEntry {
            id: name.to_string(),
            name: name.to_string(),
            shelf: shelf.map(str::to_string),
            date: 0,
        }
    }

    fn shelf(id: &str, name: &str, parent: Option<&str>) -> Shelf {
        Shelf {
            id: id.to_string(),
            name: name.to_string(),
            parent: parent.map(str::to_string),
        }
    }

    #[test]
    fn a_taken_name_ignores_case_and_edge_spaces() {
        let lib = [entry("Plans", Some("a")), entry("Ideas", None)];
        assert!(name_taken(&lib, Some("a"), "plans"));
        assert!(name_taken(&lib, Some("a"), "  PLANS "));
        assert!(name_taken(&lib, None, "ideas"));
    }

    #[test]
    fn a_name_is_only_taken_on_its_own_shelf() {
        let lib = [entry("Plans", Some("a"))];
        assert!(!name_taken(&lib, Some("b"), "Plans"));
        assert!(!name_taken(&lib, None, "Plans"));
        assert!(!name_taken(&lib, Some("a"), "Plan"));
    }

    #[test]
    fn shelves_list_children_after_their_parent_sorted_by_name() {
        let shelves = [
            shelf("c", "zeta", None),
            shelf("d", "Beta", Some("a")),
            shelf("a", "alpha", None),
            shelf("e", "Deep", Some("d")),
        ];
        let order: Vec<(&str, usize)> = tree_order(&shelves)
            .into_iter()
            .map(|(i, depth)| (shelves[i].id.as_str(), depth))
            .collect();
        assert_eq!(order, vec![("a", 0), ("d", 1), ("e", 2), ("c", 0)]);
    }

    #[test]
    fn a_shelf_loop_in_a_damaged_index_still_ends() {
        let shelves = [shelf("a", "A", Some("b")), shelf("b", "B", Some("a"))];
        assert!(tree_order(&shelves).is_empty());
    }
}
