use crate::*;
use windows::Win32::Foundation::{COLORREF, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    DrawTextW, GetTextExtentPoint32W, IntersectClipRect, RestoreDC, SaveDC, SelectObject, SetBkMode,
    SetTextColor, Polygon, CreateSolidBrush, DeleteObject, DRAW_TEXT_FORMAT, TRANSPARENT, HDC,
    HFONT, HGDIOBJ,
};
use windows::Win32::Graphics::GdiPlus::{
    GdipAddPathArc, GdipAddPathLine, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath,
    GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
    GdipDeletePen, GdipDrawArc, GdipDrawLine, GdipDrawPath, GdipFillEllipse, GdipFillPath,
    GdipFillRectangle, GdipSetSmoothingMode, FillModeAlternate, GpGraphics, SmoothingModeAntiAlias,
    UnitPixel,
};

unsafe fn draw_text(hdc: HDC, s: &str, mut rc: RECT, color: COLORREF, font: HFONT, flags: u32) {
    if s.is_empty() { return; }
    let old = SelectObject(hdc, HGDIOBJ(font.0));
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    let mut w: Vec<u16> = s.encode_utf16().collect();
    let _ = DrawTextW(hdc, &mut w, &mut rc, DRAW_TEXT_FORMAT(flags));
    SelectObject(hdc, old);
}

unsafe fn measure(hdc: HDC, s: &str, font: HFONT) -> i32 {
    let old = SelectObject(hdc, HGDIOBJ(font.0));
    let w: Vec<u16> = s.encode_utf16().collect();
    let mut sz = SIZE::default();
    let _ = GetTextExtentPoint32W(hdc, &w, &mut sz);
    SelectObject(hdc, old);
    sz.cx
}

fn gp_graphics(hdc: HDC) -> Option<*mut GpGraphics> {
    let mut g: *mut GpGraphics = std::ptr::null_mut();
    let st = unsafe { GdipCreateFromHDC(hdc, &mut g) };
    if st.0 == 0 && !g.is_null() {
        unsafe { GdipSetSmoothingMode(g, SmoothingModeAntiAlias); }
        Some(g)
    } else {
        None
    }
}
fn gp_release(g: Option<*mut GpGraphics>) {
    if let Some(g) = g {
        unsafe { GdipDeleteGraphics(g); }
    }
}
unsafe fn draw_scrollbar(g: Option<*mut GpGraphics>, view: RECT, content_h: i32, view_h: i32, scroll: i32, s: &dyn Fn(i32) -> i32) {
    if content_h <= view_h || view_h <= 0 || view.bottom <= view.top { return; }
    let w = s(6);
    let track = RECT { left: view.right - s(3) - w, top: view.top + s(4), right: view.right - s(3), bottom: view.bottom - s(4) };
    let track_h = (track.bottom - track.top).max(1);
    gp_round_rect(g, track, w / 2, Some(C_SOFT), None, 0.0);
    let th = ((track_h as f32) * (view_h as f32) / (content_h as f32)).round() as i32;
    let th = th.max(s(26)).min(track_h);
    let max_scroll = (content_h - view_h).max(1);
    let max_top = (track_h - th).max(0);
    let ty = track.top + (max_top as i64 * scroll as i64 / max_scroll as i64) as i32;
    gp_round_rect(g, RECT { left: track.left, top: ty, right: track.right, bottom: ty + th }, w / 2, Some(C_BORDER_STRONG), None, 0.0);
}
fn gp_round_rect(g: Option<*mut GpGraphics>, rc: RECT, radius: i32, fill: Option<COLORREF>, stroke: Option<COLORREF>, sw: f32) {
    let Some(g) = g else { return; };
    let (x, y, w, h) = (rc.left as f32, rc.top as f32, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);
    if w <= 0.0 || h <= 0.0 { return; }
    let r = (radius as f32).min(w / 2.0).min(h / 2.0).max(0.0);
    unsafe {
        if r <= 0.5 {
            if let Some(c) = fill {
                let mut b: *mut GpSolidFill = std::ptr::null_mut();
                if GdipCreateSolidFill(argb(c), &mut b).0 == 0 {
                    let _ = GdipFillRectangle(g, b as *mut windows::Win32::Graphics::GdiPlus::GpBrush, x, y, w, h);
                    GdipDeleteBrush(b as *mut windows::Win32::Graphics::GdiPlus::GpBrush);
                }
            }
            if let Some(c) = stroke {
                let mut pen: *mut windows::Win32::Graphics::GdiPlus::GpPen = std::ptr::null_mut();
                if GdipCreatePen1(argb(c), sw, UnitPixel, &mut pen).0 == 0 {
                    let _ = GdipDrawLine(g, pen, x, y, x + w, y); let _ = GdipDrawLine(g, pen, x + w, y, x + w, y + h); let _ = GdipDrawLine(g, pen, x + w, y + h, x, y + h); let _ = GdipDrawLine(g, pen, x, y + h, x, y);
                    GdipDeletePen(pen);
                }
            }
            return;
        }
        let mut path: *mut GpPath = std::ptr::null_mut();
        if GdipCreatePath(FillModeAlternate, &mut path).0 != 0 { return; }
        let d = r * 2.0;
        let _ = GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        let _ = GdipAddPathLine(path, x + r, y, x + w - r, y);
        let _ = GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        let _ = GdipAddPathLine(path, x + w, y + r, x + w, y + h - r);
        let _ = GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        let _ = GdipAddPathLine(path, x + w - r, y + h, x + r, y + h);
        let _ = GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        let _ = GdipAddPathLine(path, x, y + h - r, x, y + r);
        let _ = GdipClosePathFigure(path);
        if let Some(c) = fill {
            let mut b: *mut GpSolidFill = std::ptr::null_mut();
            if GdipCreateSolidFill(argb(c), &mut b).0 == 0 {
                let _ = GdipFillPath(g, b as *mut windows::Win32::Graphics::GdiPlus::GpBrush, path);
                GdipDeleteBrush(b as *mut windows::Win32::Graphics::GdiPlus::GpBrush);
            }
        }
        if let Some(c) = stroke {
            let mut pen: *mut windows::Win32::Graphics::GdiPlus::GpPen = std::ptr::null_mut();
            if GdipCreatePen1(argb(c), sw, UnitPixel, &mut pen).0 == 0 {
                let _ = GdipDrawPath(g, pen, path);
                GdipDeletePen(pen);
            }
        }
        GdipDeletePath(path);
    }
}
fn gp_line(g: Option<*mut GpGraphics>, x1: f32, y1: f32, x2: f32, y2: f32, color: COLORREF, width: f32) {
    let Some(g) = g else { return; };
    unsafe {
        let mut pen: *mut windows::Win32::Graphics::GdiPlus::GpPen = std::ptr::null_mut();
        if GdipCreatePen1(argb(color), width.max(1.0), UnitPixel, &mut pen).0 == 0 {
            let _ = GdipDrawLine(g, pen, x1, y1, x2, y2);
            GdipDeletePen(pen);
        }
    }
}
fn gp_ellipse_fill(g: Option<*mut GpGraphics>, rc: RECT, color: COLORREF) {
    let Some(g) = g else { return; };
    unsafe {
        let mut b: *mut GpSolidFill = std::ptr::null_mut();
        if GdipCreateSolidFill(argb(color), &mut b).0 == 0 {
            let _ = GdipFillEllipse(g, b as *mut windows::Win32::Graphics::GdiPlus::GpBrush, rc.left as f32, rc.top as f32, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);
            GdipDeleteBrush(b as *mut windows::Win32::Graphics::GdiPlus::GpBrush);
        }
    }
}
fn gp_arc_stroke(g: Option<*mut GpGraphics>, rc: RECT, start: f32, sweep: f32, color: COLORREF, width: f32) {
    let Some(g) = g else { return; };
    unsafe {
        let mut pen: *mut windows::Win32::Graphics::GdiPlus::GpPen = std::ptr::null_mut();
        if GdipCreatePen1(argb(color), width.max(1.0), UnitPixel, &mut pen).0 == 0 {
            let _ = GdipDrawArc(g, pen, rc.left as f32, rc.top as f32, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32, start, sweep);
            GdipDeletePen(pen);
        }
    }
}

unsafe fn speaker_icon(hdc: HDC, x: i32, y: i32, size: i32, color: COLORREF) {
    let sx = |v: f32| x + (v / 18.0 * size as f32).round() as i32;
    let sy = |v: f32| y + (v / 18.0 * size as f32).round() as i32;
    let pts = [
        POINT { x: sx(2.0), y: sy(6.5) },
        POINT { x: sx(5.0), y: sy(6.5) },
        POINT { x: sx(8.5), y: sy(3.5) },
        POINT { x: sx(8.5), y: sy(14.5) },
        POINT { x: sx(5.0), y: sy(11.5) },
        POINT { x: sx(2.0), y: sy(11.5) },
    ];
    let br = CreateSolidBrush(color);
    let old = SelectObject(hdc, HGDIOBJ(br.0));
    let _ = Polygon(hdc, &pts);
    SelectObject(hdc, old);
    let _ = DeleteObject(HGDIOBJ(br.0));
    if let Some(g) = gp_graphics(hdc) {
        let sw = (1.6 * size as f32 / 20.0).max(1.0);
        gp_arc_stroke(Some(g), RECT { left: sx(7.5), top: sy(4.5), right: sx(14.5), bottom: sy(13.5) }, -50.0, 100.0, color, sw);
        gp_arc_stroke(Some(g), RECT { left: sx(7.5), top: sy(2.0), right: sx(18.5), bottom: sy(16.0) }, -50.0, 100.0, color, sw);
        gp_release(Some(g));
    }
}

unsafe fn spinner_icon(hdc: HDC, cx: i32, cy: i32, size: i32, angle: i32, color: COLORREF) {
    if let Some(g) = gp_graphics(hdc) {
        let r = (size / 2).max(2);
        let rc = RECT { left: cx - r, top: cy - r, right: cx + r, bottom: cy + r };
        gp_arc_stroke(Some(g), rc, 0.0, 360.0, C_BORDER_STRONG, 2.0);
        gp_arc_stroke(Some(g), rc, angle as f32, 250.0, color, 2.4);
        gp_release(Some(g));
    }
}

unsafe fn pin_icon(hdc: HDC, cx: i32, cy: i32, size: i32, color: COLORREF) {
    let g = gp_graphics(hdc);
    let sc = size as f32 / 18.0;
    let ox = cx as f32 - 9.0 * sc;
    let oy = cy as f32 - 9.0 * sc;
    let px = |v: f32| ox + v * sc;
    let py = |v: f32| oy + v * sc;
    gp_round_rect(g, RECT { left: px(4.5) as i32, top: py(1.8) as i32, right: px(13.5) as i32, bottom: py(7.0) as i32 }, (2.4 * sc) as i32, Some(color), None, 0.0);
    let pts = [
        POINT { x: px(6.8) as i32, y: py(7.0) as i32 },
        POINT { x: px(11.2) as i32, y: py(7.0) as i32 },
        POINT { x: px(10.2) as i32, y: py(11.2) as i32 },
        POINT { x: px(7.8) as i32, y: py(11.2) as i32 },
    ];
    let br = CreateSolidBrush(color);
    let old = SelectObject(hdc, HGDIOBJ(br.0));
    let _ = Polygon(hdc, &pts);
    SelectObject(hdc, old);
    let _ = DeleteObject(HGDIOBJ(br.0));
    gp_line(g, px(9.0), py(11.0), px(9.0), py(17.0), color, (1.7 * sc).max(1.0));
    gp_release(g);
}

unsafe fn wrap_lines(hdc: HDC, text: &str, font: HFONT, max_w: i32) -> Vec<String> {
    let max_w = max_w.max(10);
    let mut lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        if para.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut tokens: Vec<String> = Vec::new();
        let mut ascii = String::new();
        for ch in para.chars() {
            if ch.is_ascii() && ch != ' ' {
                ascii.push(ch);
            } else {
                if !ascii.is_empty() {
                    tokens.push(std::mem::take(&mut ascii));
                }
                if ch == ' ' {
                    tokens.push(" ".to_string());
                } else {
                    tokens.push(ch.to_string());
                }
            }
        }
        if !ascii.is_empty() { tokens.push(ascii); }
        let mut cur = String::new();
        let mut pending_space = false;
        for tok in tokens {
            if tok == " " {
                if !cur.is_empty() { pending_space = true; }
                continue;
            }
            let candidate = if pending_space { format!("{} {}", cur, tok) } else { format!("{}{}", cur, tok) };
            if !cur.is_empty() && measure(hdc, &candidate, font) > max_w {
                lines.push(cur.clone());
                cur.clear();
                pending_space = false;
                let tw = measure(hdc, &tok, font);
                if tw > max_w {
                    let mut piece = String::new();
                    for ch in tok.chars() {
                        let test = format!("{}{}", piece, ch);
                        if !piece.is_empty() && measure(hdc, &test, font) > max_w {
                            lines.push(piece.clone());
                            piece.clear();
                        }
                        piece.push(ch);
                    }
                    cur = piece;
                } else {
                    cur = tok;
                }
            } else {
                cur = candidate;
                pending_space = false;
            }
        }
        lines.push(cur);
    }
    if lines.is_empty() { lines.push(String::new()); }
    lines
}

unsafe fn draw_wrapped(hdc: HDC, lines: &[String], x: i32, y: i32, w: i32, line_h: i32, color: COLORREF, font: HFONT) {
    for (i, line) in lines.iter().enumerate() {
        let rc = RECT { left: x, top: y + i as i32 * line_h, right: x + w, bottom: y + (i as i32 + 1) * line_h };
        draw_text(hdc, line, rc, color, font, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    }
}

#[derive(Clone)]
struct Seg {
    text: String,
    font: HFONT,
    color: COLORREF,
}
#[derive(Clone)]
struct Tok {
    text: String,
    font: HFONT,
    color: COLORREF,
    space: bool,
}
fn tokenize_segments(segs: &[Seg]) -> Vec<Tok> {
    let mut out = Vec::new();
    for seg in segs {
        let mut ascii = String::new();
        for ch in seg.text.chars() {
            if ch.is_ascii() && ch != ' ' {
                ascii.push(ch);
            } else {
                if !ascii.is_empty() {
                    out.push(Tok { text: std::mem::take(&mut ascii), font: seg.font, color: seg.color, space: false });
                }
                if ch == ' ' {
                    out.push(Tok { text: " ".into(), font: seg.font, color: seg.color, space: true });
                } else {
                    out.push(Tok { text: ch.to_string(), font: seg.font, color: seg.color, space: false });
                }
            }
        }
        if !ascii.is_empty() {
            out.push(Tok { text: ascii, font: seg.font, color: seg.color, space: false });
        }
    }
    out
}
unsafe fn layout_tokens(hdc: HDC, tokens: &[Tok], max_w: i32) -> (Vec<(i32, i32, usize)>, i32) {
    let mut placements: Vec<(i32, i32, usize)> = Vec::new();
    let mut cx = 0;
    let mut line = 0;
    let mut any = false;
    for (i, t) in tokens.iter().enumerate() {
        let w = measure(hdc, &t.text, t.font);
        if t.space {
            if cx == 0 { continue; }
            if cx + w > max_w {
                line += 1;
                cx = 0;
                continue;
            }
            placements.push((cx, line, i));
            cx += w;
            any = true;
            continue;
        }
        if cx > 0 && cx + w > max_w {
            line += 1;
            cx = 0;
        }
        placements.push((cx, line, i));
        cx += w;
        any = true;
    }
    let lines = if any { line + 1 } else { 0 };
    (placements, lines)
}
unsafe fn draw_flow(hdc: HDC, segs: &[Seg], x: i32, y: i32, max_w: i32, line_h: i32) -> i32 {
    let tokens = tokenize_segments(segs);
    let (placements, lines) = layout_tokens(hdc, &tokens, max_w);
    for (px, line, ti) in &placements {
        let t = &tokens[*ti];
        let rc = RECT { left: x + *px, top: y + *line * line_h, right: x + max_w, bottom: y + (*line + 1) * line_h };
        draw_text(hdc, &t.text, rc, t.color, t.font, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    }
    lines * line_h
}
unsafe fn flow_height(hdc: HDC, segs: &[Seg], max_w: i32, line_h: i32) -> i32 {
    let tokens = tokenize_segments(segs);
    let (_, lines) = layout_tokens(hdc, &tokens, max_w);
    lines * line_h
}

fn is_hover(app: &AppState, act: &Action) -> bool {
    app.hover.as_ref() == Some(act)
}

impl AppState {
    // -----------------------------------------------------------------------
    // Main window
    // -----------------------------------------------------------------------
    pub unsafe fn paint_main(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let (w, h) = (rc.right, rc.bottom);
        let g = gp_graphics(hdc);
        gp_round_rect(g, rc, 0, Some(C_BG), None, 0.0);
        self.main_hits.clear();
        self.layout_children();

        // Header: logo
        let logo = RECT { left: s(34), top: s(18), right: s(84), bottom: s(68) };
        gp_round_rect(g, logo, s(14), Some(C_ACCENT), None, 0.0);
        draw_text(hdc, "译", logo, C_WHITE, self.fonts.logo30, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);

        // Window buttons (no maximize)
        let close_rc = RECT { left: w - s(34) - s(38), top: s(26), right: w - s(34), bottom: s(60) };
        let min_rc = RECT { left: close_rc.left - s(10) - s(38), top: s(26), right: close_rc.left - s(10), bottom: s(60) };
        for (r, act, glyph) in [(min_rc, Action::Minimize, 0), (close_rc, Action::CloseToTray, 1)] {
            if is_hover(self, &act) {
                gp_round_rect(g, r, s(9), Some(C_SOFT), None, 0.0);
            }
            let cx = (r.left + r.right) / 2;
            let cy = (r.top + r.bottom) / 2;
            if glyph == 0 {
                gp_line(g, (r.left + s(12)) as f32, cy as f32, (r.right - s(12)) as f32, cy as f32, C_TITLE, s(2).max(1) as f32);
            } else {
                let a = s(12);
                gp_line(g, (cx - a) as f32, (cy - a) as f32, (cx + a) as f32, (cy + a) as f32, C_TITLE, s(2).max(1) as f32);
                gp_line(g, (cx - a) as f32, (cy + a) as f32, (cx + a) as f32, (cy - a) as f32, C_TITLE, s(2).max(1) as f32);
            }
            self.main_hits.push((r, act));
        }

        // Header buttons: 语言包管理 / 设置 / 关于
        let specs: [(&str, Action); 3] = [("语言包管理", Action::ManagePackages), ("设置", Action::Settings), ("关于", Action::About)];
        let mut widths = [0i32; 3];
        for (i, (txt, _)) in specs.iter().enumerate() {
            widths[i] = measure(hdc, txt, self.fonts.body15) + s(36);
        }
        let total_w: i32 = widths.iter().sum::<i32>() + s(8) * 2;
        let mut hx = min_rc.left - s(12) - total_w;
        let hy = s(27);
        for (i, (txt, act)) in specs.iter().enumerate() {
            let r = RECT { left: hx, top: hy, right: hx + widths[i], bottom: hy + s(36) };
            if is_hover(self, act) {
                gp_round_rect(g, r, s(10), Some(C_SOFT), Some(C_BORDER_STRONG), s(1) as f32);
            } else {
                gp_round_rect(g, r, s(10), None, Some(C_BORDER_STRONG), s(1) as f32);
            }
            draw_text(hdc, txt, r, C_TITLE, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.main_hits.push((r, act.clone()));
            hx += widths[i] + s(8);
        }

        // Translator card
        let card = RECT { left: s(34), top: s(84), right: w - s(34), bottom: s(84) + s(342) };
        gp_round_rect(g, card, s(18), Some(C_CARD), Some(C_BORDER), s(1) as f32);
        let row_y = card.top + s(18);
        let lang_h = s(40);

        // Source pill
        let src_text = if self.auto_detect {
            "自动检测 ▾".to_string()
        } else {
            format!("{} ▾", self.lang_name(&self.source_lang))
        };
        let src_w = (measure(hdc, &src_text, self.fonts.body16) + s(44)).max(s(96));
        let src_rc = RECT { left: card.left + s(26), top: row_y, right: card.left + s(26) + src_w, bottom: row_y + lang_h };
        let src_hover = is_hover(self, &Action::LangSource);
        gp_round_rect(g, src_rc, s(20), Some(if src_hover { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, &src_text, src_rc, C_TITLE, self.fonts.body16, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.main_src_pill_rc = src_rc;
        self.main_hits.push((src_rc, Action::LangSource));

        // Swap button sits in the middle between source and target pills
        let gap = s(10);
        let swap_rc = RECT { left: src_rc.right + gap, top: row_y + s(1), right: src_rc.right + gap + s(38), bottom: row_y + s(39) };

        // Target pill
        let tgt_text = format!("{} ▾", self.lang_name(&self.target_lang));
        let tgt_w = (measure(hdc, &tgt_text, self.fonts.body16) + s(44)).max(s(96));
        let tgt_rc = RECT { left: swap_rc.right + gap, top: row_y, right: swap_rc.right + gap + tgt_w, bottom: row_y + lang_h };
        let tgt_hover = is_hover(self, &Action::LangTarget);
        gp_round_rect(g, tgt_rc, s(20), Some(if tgt_hover { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, &tgt_text, tgt_rc, C_TITLE, self.fonts.body16, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.main_tgt_pill_rc = tgt_rc;
        self.main_hits.push((tgt_rc, Action::LangTarget));

        if is_hover(self, &Action::SwapLang) {
            gp_ellipse_fill(g, swap_rc, C_SOFT_HOVER);
        } else {
            gp_ellipse_fill(g, swap_rc, C_SOFT);
        }
        // Draw swap arrows
        let scx = (swap_rc.left + swap_rc.right) / 2;
        let scy = (swap_rc.top + swap_rc.bottom) / 2;
        let lw = 1.7 * scale;
        gp_line(g, (scx - s(8)) as f32, (scy - s(4)) as f32, (scx + s(8)) as f32, (scy - s(4)) as f32, C_TITLE, lw);
        gp_line(g, (scx + s(8)) as f32, (scy - s(4)) as f32, (scx + s(4)) as f32, (scy - s(8)) as f32, C_TITLE, lw);
        gp_line(g, (scx + s(8)) as f32, (scy - s(4)) as f32, (scx + s(4)) as f32, scy as f32, C_TITLE, lw);
        gp_line(g, (scx - s(8)) as f32, (scy + s(4)) as f32, (scx + s(8)) as f32, (scy + s(4)) as f32, C_TITLE, lw);
        gp_line(g, (scx - s(8)) as f32, (scy + s(4)) as f32, (scx - s(4)) as f32, (scy + s(8)) as f32, C_TITLE, lw);
        gp_line(g, (scx - s(8)) as f32, (scy + s(4)) as f32, (scx - s(4)) as f32, scy as f32, C_TITLE, lw);
        self.main_hits.push((swap_rc, Action::SwapLang));

        // Divider between input areas
        let div_x = s(570);
        gp_line(g, div_x as f32, s(158) as f32, div_x as f32, s(366) as f32, C_BORDER, s(1).max(1) as f32);

        // Bottom row
        let bottom_y = card.bottom - s(16) - s(38);
        // Left speaker (source)
        let sp1 = RECT { left: card.left + s(26), top: bottom_y, right: card.left + s(26) + s(38), bottom: bottom_y + s(38) };
        let hov1 = is_hover(self, &Action::SpeakSource);
        gp_ellipse_fill(g, sp1, if hov1 { C_SOFT_HOVER } else { C_SOFT });
        if self.tts_loading == Some(TTS_MAIN_SOURCE) {
            spinner_icon(hdc, (sp1.left + sp1.right) / 2, (sp1.top + sp1.bottom) / 2, s(18), self.tts_spin, C_ACCENT);
        } else {
            speaker_icon(hdc, sp1.left + s(9), sp1.top + s(9), s(20), C_TITLE);
        }
        self.main_hits.push((sp1, Action::SpeakSource));

        // Clear button
        let clr = RECT { left: div_x - s(28) - s(38), top: bottom_y, right: div_x - s(28), bottom: bottom_y + s(38) };
        let hovc = is_hover(self, &Action::ClearInput);
        gp_ellipse_fill(g, clr, if hovc { C_SOFT_HOVER } else { C_SOFT });
        let ccx = (clr.left + clr.right) / 2;
        let ccy = (clr.top + clr.bottom) / 2;
        gp_line(g, (ccx - s(6)) as f32, (ccy - s(6)) as f32, (ccx + s(6)) as f32, (ccy + s(6)) as f32, C_TITLE, s(2).max(1) as f32);
        gp_line(g, (ccx - s(6)) as f32, (ccy + s(6)) as f32, (ccx + s(6)) as f32, (ccy - s(6)) as f32, C_TITLE, s(2).max(1) as f32);
        self.main_hits.push((clr, Action::ClearInput));
        // Counter
        let count_text = format!("{}/5000", self.source_text.chars().count());
        let cw = measure(hdc, &count_text, self.fonts.body14);
        let crc = RECT { left: clr.left - s(10) - cw, top: bottom_y, right: clr.left - s(10), bottom: bottom_y + s(38) };
        draw_text(hdc, &count_text, crc, C_COUNTER, self.fonts.body14, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

        // Right column buttons
        let sp2 = RECT { left: div_x + s(24), top: bottom_y, right: div_x + s(24) + s(38), bottom: bottom_y + s(38) };
        let hov2 = is_hover(self, &Action::SpeakOutput);
        gp_ellipse_fill(g, sp2, if hov2 { C_SOFT_HOVER } else { C_SOFT });
        let out_color = if self.output_text.trim().is_empty() || self.translating { C_COUNTER } else { C_TITLE };
        if self.tts_loading == Some(TTS_MAIN_OUTPUT) {
            spinner_icon(hdc, (sp2.left + sp2.right) / 2, (sp2.top + sp2.bottom) / 2, s(18), self.tts_spin, C_ACCENT);
        } else {
            speaker_icon(hdc, sp2.left + s(9), sp2.top + s(9), s(20), out_color);
        }
        self.main_hits.push((sp2, Action::SpeakOutput));
        let copy_label = if self.copy_main_reset { "已复制 ✓" } else { "复制" };
        let copy_w = (measure(hdc, copy_label, self.fonts.body15) + s(44)).max(s(84));
        let copy_rc = RECT { left: w - s(34) - s(26) - copy_w, top: bottom_y + s(2), right: w - s(34) - s(26), bottom: bottom_y + s(36) };
        let hov3 = is_hover(self, &Action::CopyOutput);
        gp_round_rect(g, copy_rc, s(17), Some(if hov3 { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, copy_label, copy_rc, C_ACCENT_DARK, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.main_hits.push((copy_rc, Action::CopyOutput));

        // Info card
        let info = RECT { left: s(34), top: s(442), right: w - s(34), bottom: h - s(26) };
        gp_round_rect(g, info, s(16), Some(C_CARD), Some(C_BORDER), s(1) as f32);
        let head_x = info.left + s(20);
        let head_y = info.top + s(16);
        draw_text(hdc, "翻译历史", RECT { left: head_x, top: head_y, right: head_x + s(140), bottom: head_y + s(26) }, C_TITLE, self.fonts.card17, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let tw = measure(hdc, "翻译历史", self.fonts.card17);
        draw_text(hdc, &format!("{} 条", self.history.len()), RECT { left: head_x + tw + s(12), top: head_y, right: head_x + tw + s(100), bottom: head_y + s(26) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let clr_text = "清空";
        let clrw = measure(hdc, clr_text, self.fonts.body14);
        let clr_rc = RECT { left: info.right - s(20) - clrw - s(16), top: head_y, right: info.right - s(20), bottom: head_y + s(26) };
        if !self.history.is_empty() {
            draw_text(hdc, clr_text, clr_rc, C_ACCENT, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.main_hits.push((clr_rc, Action::ClearHistory));
        }
        let view = RECT { left: info.left + s(20), top: head_y + s(26) + s(10), right: info.right - s(20), bottom: info.bottom - s(16) };
        let view_h = (view.bottom - view.top).max(0);
        self.hist_view_h = view_h;
        self.dict_view_h = view_h;

        if self.source_text.trim().is_empty() {
            self.dict_result = None;
            let history = self.history.clone();
            if history.is_empty() {
                draw_text(hdc, "暂无翻译历史", RECT { left: view.left, top: view.top + s(4), right: view.right, bottom: view.top + s(30) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                self.hist_content_h = 0;
                self.hist_scroll = 0;
            } else {
                let chip_h = s(38);
                let gap = s(8);
                let pad_x = s(18);
                let max_w = view.right - view.left;
                // first pass calculate height and clamp scroll
                let scroll = self.hist_scroll;
                let dc = SaveDC(hdc);
                let _ = IntersectClipRect(hdc, view.left, view.top, view.right, view.bottom);
                let mut x = view.left;
                let mut y = view.top - scroll;
                let mut max_bottom = view.top - scroll;
                for (idx, hitem) in history.iter().enumerate() {
                    let mut txt: String = hitem.input.chars().take(18).collect();
                    if hitem.input.chars().count() > 18 { txt.push('…'); }
                    let tw = measure(hdc, &txt, self.fonts.body15);
                    let chip_w = (tw + pad_x * 2).min(max_w);
                    if x + chip_w > view.right && x > view.left {
                        x = view.left;
                        y += chip_h + gap;
                    }
                    let rcc = RECT { left: x, top: y, right: x + chip_w, bottom: y + chip_h };
                    let act = Action::History(idx);
                    if rcc.bottom > view.top && rcc.top < view.bottom {
                        let hov = is_hover(self, &act);
                        gp_round_rect(g, rcc, s(18), Some(if hov { C_SOFT_HOVER } else { C_CHIP }), Some(C_CHIP_BORDER), s(1) as f32);
                        let trc = RECT { left: rcc.left + pad_x, top: rcc.top, right: rcc.right - s(8), bottom: rcc.bottom };
                        draw_text(hdc, &txt, trc, C_TITLE, self.fonts.body15, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                        self.main_hits.push((rcc, act));
                    }
                    max_bottom = max_bottom.max(rcc.bottom);
                    x = rcc.right + gap;
                }
                let content = (max_bottom + scroll) - view.top;
                self.hist_content_h = content.max(0);
                RestoreDC(hdc, dc);
                let max_scroll = (self.hist_content_h - view_h).max(0);
                if self.hist_scroll > max_scroll { self.hist_scroll = max_scroll; }
            }
        } else if let Some(dr) = self.dict_result.clone() {
            let dc = SaveDC(hdc);
            let _ = IntersectClipRect(hdc, view.left, view.top, view.right, view.bottom);
            let scroll = self.dict_scroll;
            let max_w = view.right - view.left;
            let mut y = view.top - scroll;
            if dr.entries.is_empty() {
                let msg = if dr.error { "词典释义加载失败（需要联网）" } else { "未找到词典释义" };
                draw_text(hdc, msg, RECT { left: view.left, top: y, right: view.right, bottom: y + s(28) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                self.dict_content_h = s(28);
            } else if dr.kind == "en" {
                let head = if dr.headword.trim().is_empty() { self.dict_query.clone() } else { dr.headword.clone() };
                let hw = measure(hdc, &head, self.fonts.dict30);
                draw_text(hdc, &head, RECT { left: view.left, top: y, right: view.left + hw + s(8), bottom: y + s(42) }, C_ACCENT, self.fonts.dict30, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                let mut ph = String::new();
                if !dr.phonetic_us.is_empty() { ph.push_str(&format!("美 [{}]", dr.phonetic_us)); }
                if !dr.phonetic_uk.is_empty() {
                    if !ph.is_empty() { ph.push_str("    "); }
                    ph.push_str(&format!("英 [{}]", dr.phonetic_uk));
                }
                if !ph.is_empty() {
                    draw_text(hdc, &ph, RECT { left: view.left + hw + s(18), top: y + s(4), right: view.right, bottom: y + s(42) }, C_MUTED, self.fonts.body15, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                }
                y += s(46);
                for (i, entry) in dr.entries.iter().take(12).enumerate() {
                    let segs = vec![
                        Seg { text: entry.pos.clone(), font: self.fonts.body15s, color: C_ACCENT },
                        Seg { text: "  ".into(), font: self.fonts.body15, color: C_TEXT },
                        Seg { text: entry.meaning.clone(), font: self.fonts.body15, color: C_TITLE },
                    ];
                    let lh = s(26);
                    let eh = draw_flow(hdc, &segs, view.left, y, max_w, lh);
                    let eh = if eh == 0 { lh } else { eh };
                    y += eh + if i + 1 < dr.entries.len().min(12) { s(8) } else { 0 };
                }
                self.dict_content_h = (y + scroll - view.top).max(0);
            } else {
                for (i, entry) in dr.entries.iter().take(12).enumerate() {
                    let clickable = !entry.word.trim().is_empty() && entry.word.trim().to_lowercase() != self.dict_query.trim().to_lowercase();
                    let act = Action::DictWord(entry.word.clone());
                    let hov = clickable && is_hover(self, &act);
                    let word_color = if clickable { if hov { C_ACCENT_DARK } else { C_ACCENT } } else { C_TITLE };
                    let segs = vec![
                        Seg { text: entry.word.clone(), font: self.fonts.entry17b, color: word_color },
                        Seg { text: "  ".into(), font: self.fonts.body15, color: C_TEXT },
                        Seg { text: entry.pos.clone(), font: self.fonts.body14, color: C_MUTED },
                        Seg { text: "  ".into(), font: self.fonts.body15, color: C_TEXT },
                        Seg { text: entry.meaning.clone(), font: self.fonts.body15, color: C_TITLE },
                    ];
                    let lh = s(27);
                    let tokens = tokenize_segments(&segs);
                    let (placements, lines) = layout_tokens(hdc, &tokens, max_w);
                    let eh = (lines * lh).max(lh);
                    if clickable {
                        let word_tokens = tokenize_segments(&segs[0..1]).len();
                        let mut wr: Option<RECT> = None;
                        for (px, line, ti) in &placements {
                            if *ti < word_tokens {
                                let tw = measure(hdc, &tokens[*ti].text, tokens[*ti].font);
                                let r = RECT { left: view.left + *px, top: y + *line * lh, right: view.left + *px + tw, bottom: y + (*line + 1) * lh };
                                wr = Some(match wr {
                                    None => r,
                                    Some(o) => RECT { left: o.left.min(r.left), top: o.top.min(r.top), right: o.right.max(r.right), bottom: o.bottom.max(r.bottom) },
                                });
                            }
                        }
                        if let Some(r) = wr {
                            if r.bottom > view.top && r.top < view.bottom {
                                self.main_hits.push((r, act));
                            }
                        }
                    }
                    for (px, line, ti) in &placements {
                        let t = &tokens[*ti];
                        let trc = RECT { left: view.left + *px, top: y + *line * lh, right: view.right, bottom: y + (*line + 1) * lh };
                        draw_text(hdc, &t.text, trc, t.color, t.font, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
                    }
                    y += eh + if i + 1 < dr.entries.len().min(12) { s(9) } else { 0 };
                }
                self.dict_content_h = (y + scroll - view.top).max(0);
            }
            RestoreDC(hdc, dc);
            let max_scroll = (self.dict_content_h - view_h).max(0);
            if self.dict_scroll > max_scroll { self.dict_scroll = max_scroll; }
        } else if self.dict_loading {
            draw_text(hdc, "正在查询词典…", RECT { left: view.left, top: view.top, right: view.right, bottom: view.top + s(28) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            self.dict_content_h = 0;
            self.dict_scroll = 0;
        }

        // Output box hover scrollbar: painted in the card gutter just to the
        // right of the read-only output EDIT, only while the pointer is over
        // the output area and the text actually overflows.
        let (total, visible, first) = self.output_scroll_metrics();
        let max_first = (total - visible).max(0);
        self.out_scroll_track = RECT::default();
        self.out_scroll_thumb = RECT::default();
        self.out_scroll_max_first = max_first;
        self.out_scroll_visible = visible;
        if self.out_hover && max_first > 0 {
            let out_right = s(1080);
            let out_top = s(152);
            let out_h = s(210);
            let bw = s(6);
            let track = RECT {
                left: out_right + s(6),
                top: out_top + s(6),
                right: out_right + s(6) + bw,
                bottom: out_top + out_h - s(6),
            };
            let track_h = (track.bottom - track.top).max(1);
            let th = (((track_h as f32) * (visible as f32) / (total.max(1) as f32)).round() as i32)
                .max(s(26))
                .min(track_h);
            let max_top = (track_h - th).max(0);
            let ty = track.top + (max_top as i64 * first as i64 / max_first as i64) as i32;
            let thumb = RECT { left: track.left, top: ty, right: track.right, bottom: ty + th };
            gp_round_rect(g, track, bw / 2, Some(C_SOFT), None, 0.0);
            gp_round_rect(
                g,
                thumb,
                bw / 2,
                Some(if self.out_scroll_dragging { C_MUTED } else { C_COUNTER }),
                None,
                0.0,
            );
            self.out_scroll_track = track;
            self.out_scroll_thumb = thumb;
        }
        gp_release(g);
    }

    // -----------------------------------------------------------------------
    // Popup
    // -----------------------------------------------------------------------
    pub unsafe fn measure_popup_height(&self, hdc: HDC) -> i32 {
        let lay = self.popup_layout(hdc);
        lay.total_h
    }

    fn popup_layout(&self, hdc: HDC) -> PopupLayout {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let w = s(500);
        let header_h = s(46);
        let body_top = s(48);
        let margin = s(22);
        let inner_w = w - margin * 2;
        let bottom_pad = s(18);
        if self.popup.query.trim().is_empty() {
            let msg = "未检测到选中的文本或剪贴板内容";
            let lines = unsafe { wrap_lines(hdc, msg, self.fonts.body14, inner_w) };
            let lh = s(24);
            let body_h = (lines.len() as i32 * lh).max(lh) + s(12);
            return PopupLayout {
                w, header_h, body_top, source_lh: s(34), trans_lh: s(31),
                source_lines: lines, trans_lines: Vec::new(), speak_btn_rc: RECT::default(),
                total_h: body_top + body_h + bottom_pad, empty_message: true, ..Default::default()
            };
        }
        let speak_label = "朗读";
        let speak_w = s(30) + s(17) + s(6) + unsafe { measure(hdc, speak_label, self.fonts.body14) };
        let source_max_w = (inner_w - speak_w - s(10)).max(s(80));
        let source_lines = unsafe { wrap_lines(hdc, &self.popup.query, self.fonts.popup24, source_max_w) };
        let source_lh = s(34);
        let source_text_h = (source_lines.len() as i32 * source_lh).max(source_lh);
        let source_block_h = source_text_h.max(s(38));
        let speak_btn_rc = RECT { left: w - margin - speak_w, top: body_top, right: w - margin, bottom: body_top + s(38) };

        let trans_text = if self.popup.loading && self.popup.translation.is_empty() {
            "翻译中…".to_string()
        } else if !self.popup.error.is_empty() && self.popup.translation.is_empty() {
            self.popup.error.clone()
        } else {
            self.popup.translation.clone()
        };
        let trans_lines = if trans_text.is_empty() { Vec::new() } else { unsafe { wrap_lines(hdc, &trans_text, self.fonts.popup21, inner_w) } };
        let trans_lh = s(31);
        let trans_text_h = (trans_lines.len() as i32 * trans_lh).max(if self.popup.translation.is_empty() { s(31) } else { 0 });
        let trans_block_h = trans_text_h.max(s(38));

        let action_row_h = s(38);
        let mut y = body_top + source_block_h + s(10) + s(1) + s(11) + trans_block_h + s(10);

        // Dict box
        let dict_entries: Vec<DictEntry> = self.popup.dict.as_ref().map(|d| d.entries.iter().take(5).cloned().collect()).unwrap_or_default();
        let show_dict = self.popup.query.chars().count() <= 80 && !dict_entries.is_empty();
        let mut dict_h = 0;
        
        let mut dict_layout: Vec<DictLine> = Vec::new();
        if show_dict {
            let box_w = inner_w;
            let pad_x = s(12);
            let pad_y = s(12);
            let max_w = box_w - pad_x * 2;
            let lh = s(22);
            let mut cy = pad_y;
            let kind = self.popup.dict.as_ref().map(|d| d.kind.clone()).unwrap_or_default();
            for (i, e) in dict_entries.iter().enumerate() {
                let clickable = kind == "zh" && !e.word.trim().is_empty() && e.word.trim().to_lowercase() != self.popup.query.trim().to_lowercase();
                let segs = if kind == "zh" {
                    vec![
                        Seg { text: e.word.clone(), font: self.fonts.body14b, color: if clickable { C_ACCENT } else { C_TITLE } },
                        Seg { text: " ".into(), font: self.fonts.body14, color: C_TEXT },
                        Seg { text: e.pos.clone(), font: self.fonts.body14, color: C_MUTED },
                        Seg { text: " ".into(), font: self.fonts.body14, color: C_TEXT },
                        Seg { text: e.meaning.clone(), font: self.fonts.body14, color: C_TEXT },
                    ]
                } else {
                    vec![
                        Seg { text: e.pos.clone(), font: self.fonts.body14b, color: C_ACCENT },
                        Seg { text: " ".into(), font: self.fonts.body14, color: C_TEXT },
                        Seg { text: e.meaning.clone(), font: self.fonts.body14, color: C_TEXT },
                    ]
                };
                let (_, lines) = unsafe { layout_tokens(hdc, &tokenize_segments(&segs), max_w) };
                let eh = (lines * lh).max(lh);
                dict_layout.push(DictLine { segs, rel_y: cy, h: eh, clickable_word: if clickable { Some(e.word.clone()) } else { None } });
                cy += eh + if i + 1 < dict_entries.len() { s(4) } else { 0 };
            }
            dict_h = cy + pad_y;
        }
        let dict_top = y + action_row_h + s(10);
        let total_h = if show_dict { dict_top + dict_h + bottom_pad } else { y + action_row_h + bottom_pad };

        PopupLayout {
            w, header_h, body_top, source_lh, trans_lh,
            source_lines, trans_lines, speak_btn_rc,
            source_block_h, trans_block_h, trans_text, action_row_h,
            trans_y: body_top + source_block_h + s(10) + s(1) + s(11),
            action_y: y,
            show_dict, dict_top, dict_h, dict_layout,
            inner_w, margin, total_h,
            empty_message: false,
            ..Default::default()
        }
    }

    pub unsafe fn paint_popup(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let w = rc.right.max(s(500));
        let g = gp_graphics(hdc);
        gp_round_rect(g, RECT { left: 0, top: 0, right: rc.right, bottom: rc.bottom }, 0, Some(C_CARD), Some(C_BORDER_STRONG), 1.0 * scale);
        let lay = self.popup_layout(hdc);
        self.popup_hits.clear();

        // Header
        let hh = lay.header_h;
        draw_text(hdc, "⋮⋮", RECT { left: s(12), top: 0, right: s(38), bottom: hh }, C_MUTED, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        let title_x = s(40);
        let title_w = measure(hdc, "划词翻译", self.fonts.card17);
        draw_text(hdc, "划词翻译", RECT { left: title_x, top: 0, right: title_x + title_w + s(6), bottom: hh }, C_TITLE, self.fonts.card17, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        if !self.popup.from.is_empty() && !self.popup.to.is_empty() {
            let pair = format!("{} → {}", self.lang_name(&self.popup.from), self.lang_name(&self.popup.to));
            draw_text(hdc, &pair, RECT { left: title_x + title_w + s(12), top: 0, right: w - s(86), bottom: hh }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
        // pin + close
        let close_rc = RECT { left: w - s(14) - s(26), top: (hh - s(26)) / 2, right: w - s(14), bottom: (hh + s(26)) / 2 };
        let pin_rc = RECT { left: close_rc.left - s(4) - s(28), top: (hh - s(28)) / 2, right: close_rc.left - s(4), bottom: (hh + s(28)) / 2 };
        if is_hover(self, &Action::PopupPin) { gp_round_rect(g, pin_rc, s(8), Some(C_SOFT), None, 0.0); }
        pin_icon(hdc, (pin_rc.left + pin_rc.right) / 2, (pin_rc.top + pin_rc.bottom) / 2, s(18), if self.popup.pinned { C_ACCENT } else { C_MUTED });
        self.popup_hits.push((pin_rc, Action::PopupPin));
        if is_hover(self, &Action::PopupClose) { gp_round_rect(g, close_rc, s(8), Some(C_SOFT), None, 0.0); }
        let ccx = (close_rc.left + close_rc.right) / 2;
        let ccy = (close_rc.top + close_rc.bottom) / 2;
        gp_line(g, (ccx - s(5)) as f32, (ccy - s(5)) as f32, (ccx + s(5)) as f32, (ccy + s(5)) as f32, C_TITLE, s(2).max(1) as f32);
        gp_line(g, (ccx - s(5)) as f32, (ccy + s(5)) as f32, (ccx + s(5)) as f32, (ccy - s(5)) as f32, C_TITLE, s(2).max(1) as f32);
        self.popup_hits.push((close_rc, Action::PopupClose));

        if lay.empty_message {
            draw_wrapped(hdc, &lay.source_lines, s(22), lay.body_top, w - s(44), s(24), C_MUTED, self.fonts.body14);
            gp_release(g);
            return;
        }

        // Source word + speak button
        let src_color = C_TEXT;
        draw_wrapped(hdc, &lay.source_lines, s(22), lay.body_top, w - s(44), lay.source_lh, src_color, self.fonts.popup24);
        let btn = lay.speak_btn_rc;
        let hov = is_hover(self, &Action::PopupSpeakSource);
        gp_round_rect(g, btn, s(19), Some(if hov { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        if self.tts_loading == Some(TTS_POPUP_SOURCE) {
            spinner_icon(hdc, btn.left + s(14) + s(8), (btn.top + btn.bottom) / 2, s(16), self.tts_spin, C_ACCENT);
        } else {
            speaker_icon(hdc, btn.left + s(14), btn.top + (btn.bottom - btn.top - s(17)) / 2, s(17), C_TITLE);
        }
        draw_text(hdc, "朗读", RECT { left: btn.left + s(14) + s(17) + s(6), top: btn.top, right: btn.right - s(8), bottom: btn.bottom }, C_TITLE, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        self.popup_hits.push((btn, Action::PopupSpeakSource));

        // Divider
        let div_y = lay.body_top + lay.source_block_h + s(10);
        gp_line(g, s(22) as f32, div_y as f32, (w - s(22)) as f32, div_y as f32, C_BORDER, s(1).max(1) as f32);

        // Translation
        let loading_or_err = (self.popup.loading && self.popup.translation.is_empty()) || (!self.popup.error.is_empty() && self.popup.translation.is_empty());
        let trans_color = if loading_or_err { C_MUTED } else { C_TEXT };
        draw_wrapped(hdc, &lay.trans_lines, s(22), lay.trans_y, lay.inner_w, lay.trans_lh, trans_color, self.fonts.popup21);

        // Action row
        let ay = lay.action_y;
        let copy_label = if self.copy_popup_reset { "已复制 ✓" } else { "复制译文" };
        let copy_w = (measure(hdc, copy_label, self.fonts.body14) + s(32)).max(s(96));
        let copy_rc = RECT { left: w - s(22) - copy_w, top: ay, right: w - s(22), bottom: ay + lay.action_row_h };
        let hovc = is_hover(self, &Action::PopupCopy);
        gp_round_rect(g, copy_rc, s(19), Some(if hovc { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, copy_label, copy_rc, C_TITLE, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.popup_hits.push((copy_rc, Action::PopupCopy));

        let speak_t_label = "朗读译文";
        let sw = (s(30) + s(17) + s(6) + measure(hdc, speak_t_label, self.fonts.body14)).max(s(96));
        let speak_t_rc = RECT { left: copy_rc.left - s(8) - sw, top: ay, right: copy_rc.left - s(8), bottom: ay + lay.action_row_h };
        let hovt = is_hover(self, &Action::PopupSpeakTarget);
        gp_round_rect(g, speak_t_rc, s(19), Some(if hovt { C_SOFT_HOVER } else { C_SOFT }), Some(C_BORDER_STRONG), s(1) as f32);
        if self.tts_loading == Some(TTS_POPUP_TARGET) {
            spinner_icon(hdc, speak_t_rc.left + s(14) + s(8), ay + lay.action_row_h / 2, s(16), self.tts_spin, C_ACCENT);
        } else {
            speaker_icon(hdc, speak_t_rc.left + s(14), ay + (lay.action_row_h - s(17)) / 2, s(17), C_TITLE);
        }
        draw_text(hdc, speak_t_label, RECT { left: speak_t_rc.left + s(14) + s(17) + s(6), top: ay, right: speak_t_rc.right - s(8), bottom: ay + lay.action_row_h }, C_TITLE, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        self.popup_hits.push((speak_t_rc, Action::PopupSpeakTarget));

        // Dict box
        if lay.show_dict {
            let box_rc = RECT { left: s(22), top: lay.dict_top, right: w - s(22), bottom: lay.dict_top + lay.dict_h };
            gp_round_rect(g, box_rc, s(12), Some(C_DICT_BOX), None, 0.0);
            let pad_x = s(12);
            let pad_y = s(12);
            let max_w = (box_rc.right - box_rc.left) - pad_x * 2;
            let dc = SaveDC(hdc);
            let _ = IntersectClipRect(hdc, box_rc.left, box_rc.top, box_rc.right, box_rc.bottom);
            for line in &lay.dict_layout {
                let y = box_rc.top + line.rel_y;
                let tokens = tokenize_segments(&line.segs);
                let (placements, _) = layout_tokens(hdc, &tokens, max_w);
                let mut word_rect: Option<RECT> = None;
                if let Some(word) = &line.clickable_word {
                    let act = Action::PopupEntry(word.clone());
                    let hovw = self.popup_hover.as_ref() == Some(&act);
                    let word_tokens = tokenize_segments(&line.segs[0..1]).len();
                    for (px, ln, ti) in &placements {
                        if *ti < word_tokens {
                            let tw = measure(hdc, &tokens[*ti].text, tokens[*ti].font);
                            let r = RECT { left: box_rc.left + pad_x + *px, top: y + *ln * s(22), right: box_rc.left + pad_x + *px + tw, bottom: y + (*ln + 1) * s(22) };
                            word_rect = Some(match word_rect {
                                None => r,
                                Some(o) => RECT { left: o.left.min(r.left), top: o.top.min(r.top), right: o.right.max(r.right), bottom: o.bottom.max(r.bottom) },
                            });
                        }
                    }
                    if let Some(r) = word_rect {
                        self.popup_hits.push((r, act.clone()));
                    }
                    for (px, ln, ti) in &placements {
                        let t = &tokens[*ti];
                        let color = if *ti < word_tokens && hovw { C_ACCENT_DARK } else { t.color };
                        let trc = RECT { left: box_rc.left + pad_x + *px, top: y + *ln * s(22), right: box_rc.right, bottom: y + (*ln + 1) * s(22) };
                        draw_text(hdc, &t.text, trc, color, t.font, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
                    }
                } else {
                    for (px, ln, ti) in &placements {
                        let t = &tokens[*ti];
                        let trc = RECT { left: box_rc.left + pad_x + *px, top: y + *ln * s(22), right: box_rc.right, bottom: y + (*ln + 1) * s(22) };
                        draw_text(hdc, &t.text, trc, t.color, t.font, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
                    }
                }
            }
            RestoreDC(hdc, dc);
        }
        gp_release(g);
    }

    // -----------------------------------------------------------------------
    // Language popup
    // -----------------------------------------------------------------------
    pub unsafe fn paint_lang(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let (w, h) = (rc.right.max(s(500)), rc.bottom.max(s(360)));
        let g = gp_graphics(hdc);
        gp_round_rect(g, RECT { left: 0, top: 0, right: w, bottom: h }, 0, Some(C_CARD), None, 0.0);
        self.lang_hits.clear();
        let is_source = self.lang_is_source;
        let q = self.lang_query.trim().to_lowercase();

        // Quick languages row
        let quick_order = ["zh", "en", "ja", "ko", "fr", "de", "es", "ru"];
        let mut quick: Vec<(String, String)> = Vec::new();
        if is_source {
            quick.push(("__auto__".into(), "自动检测".into()));
            for c in quick_order {
                if !self.lang_installed(c) { continue; }
                quick.push((c.into(), self.lang_name(c)));
                if quick.len() >= 6 { break; }
            }
        } else {
            for c in quick_order {
                if !self.lang_installed(c) { continue; }
                quick.push((c.into(), self.lang_name(c)));
                if quick.len() >= 6 { break; }
            }
        }
        let mut qx = s(18);
        let qy = s(16);
        let qh = s(30);
        for (code, name) in &quick {
            let tw = measure(hdc, name, self.fonts.body16);
            let bw = tw + s(20);
            if qx + bw > w - s(18) { break; }
            let r = RECT { left: qx, top: qy, right: qx + bw, bottom: qy + qh };
            let active = if code == "__auto__" { is_source && self.auto_detect } else if is_source { !self.auto_detect && self.source_lang == *code } else { self.target_lang == *code };
            let act = Action::LangSelect { source: is_source, code: code.clone() };
            let hov = self.lang_hover.as_ref() == Some(&act);
            if active {
                gp_round_rect(g, r, s(8), Some(C_ACCENT_SOFT), None, 0.0);
            } else if hov {
                gp_round_rect(g, r, s(8), Some(C_SOFT), None, 0.0);
            }
            draw_text(hdc, name, r, if active { C_ACCENT } else { C_TEXT }, if active { self.fonts.body15s } else { self.fonts.body16 }, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.lang_hits.push((r, act));
            qx += bw + s(8);
        }
        // Search field backdrop (child EDIT covers it)
        let search_rc = RECT { left: s(18), top: s(58), right: w - s(18), bottom: s(98) };
        gp_round_rect(g, search_rc, s(10), Some(C_SOFT), None, 0.0);
        // Divider
        gp_line(g, s(18) as f32, s(110) as f32, (w - s(18)) as f32, s(110) as f32, C_BORDER, s(1).max(1) as f32);

        // Build filtered items
        #[derive(Clone)]
        struct Item { code: String, name: String, auto: bool, letter: String }
        let mut items: Vec<Item> = Vec::new();
        if is_source && (q.is_empty() || "自动检测".contains(&q) || "auto".contains(&q)) {
            items.push(Item { code: "__auto__".into(), name: "自动检测".into(), auto: true, letter: "Z".into() });
        }
        for (code, name) in &self.languages {
            let match_ok = q.is_empty() || name.to_lowercase().contains(&q) || code.to_lowercase().contains(&q);
            if !match_ok { continue; }
            let initial = lang_initial(name);
            items.push(Item { code: code.clone(), name: name.clone(), auto: false, letter: initial.to_string() });
        }
        // Sort by letter then name (auto first within its letter)
        items.sort_by(|a, b| {
            if a.letter != b.letter { return a.letter.cmp(&b.letter); }
            if a.auto != b.auto { return if a.auto { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }; }
            a.name.cmp(&b.name)
        });
        let col_gap = s(28);
        let col_w = (w - s(36) - col_gap) / 2;
        let half = (items.len() + 1) / 2;
        let cols = [&items[..half.min(items.len())], &items[half.min(items.len())..]];
        let view_top = s(123);
        let view_bottom = h - s(14);

        #[derive(Clone)]
        struct Entry { x: i32, y: i32, w: i32, h: i32, letter: bool, code: String, name: String, auto: bool, col: usize }
        let mut entries: Vec<Entry> = Vec::new();
        let mut max_bottom = 0i32;
        let item_h = s(32);
        let letter_h = s(24);
        for (ci, col_items) in cols.iter().enumerate() {
            let col_x = s(18) + ci as i32 * (col_w + col_gap);
            let mut yy = 0i32;
            let mut last_letter = String::new();
            for it in col_items.iter() {
                if it.letter != last_letter {
                    last_letter = it.letter.clone();
                    entries.push(Entry { x: col_x, y: yy, w: col_w, h: letter_h, letter: true, code: String::new(), name: it.letter.clone(), auto: false, col: ci });
                    yy += letter_h;
                }
                entries.push(Entry { x: col_x + s(24), y: yy, w: col_w - s(24), h: item_h, letter: false, code: it.code.clone(), name: it.name.clone(), auto: it.auto, col: ci });
                yy += item_h + s(2);
            }
            let _ = letter_h;
            max_bottom = max_bottom.max(yy);
        }
        let total_h = max_bottom;
        self.lang_content_h = total_h;
        let view_h = (view_bottom - view_top).max(0);
        let max_scroll = (total_h - view_h).max(0);
        if self.lang_scroll > max_scroll { self.lang_scroll = max_scroll; }
        let scroll = self.lang_scroll;
        let dc = SaveDC(hdc);
        let _ = IntersectClipRect(hdc, s(18), view_top, w - s(18), view_bottom);
        for e in &entries {
            let abs_y = view_top + e.y - scroll;
            if abs_y + e.h <= view_top || abs_y >= view_bottom { continue; }
            if e.letter {
                draw_text(hdc, &e.name, RECT { left: e.x, top: abs_y, right: e.x + s(22), bottom: abs_y + e.h }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                continue;
            }
            let r = RECT { left: e.x, top: abs_y, right: e.x + e.w, bottom: abs_y + e.h };
            let active = if e.auto { is_source && self.auto_detect } else if is_source { !self.auto_detect && self.source_lang == e.code } else { self.target_lang == e.code };
            let act = Action::LangSelect { source: is_source, code: e.code.clone() };
            let hov = self.lang_hover.as_ref() == Some(&act);
            if hov && !active {
                gp_round_rect(g, r, s(8), Some(C_SOFT), None, 0.0);
            }
            let trc = RECT { left: r.left + s(10), top: r.top, right: r.right - s(6), bottom: r.bottom };
            draw_text(hdc, &e.name, trc, if active { C_ACCENT } else { C_TEXT }, if active { self.fonts.body15s } else { self.fonts.body16 }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            self.lang_hits.push((r, act));
        }
        if items.is_empty() {
            draw_text(hdc, "没有找到匹配的语言", RECT { left: s(18), top: view_top + s(10), right: w - s(18), bottom: view_top + s(40) }, C_MUTED, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        }
        RestoreDC(hdc, dc);
        gp_release(g);
    }

    // -----------------------------------------------------------------------
    // Settings window
    // -----------------------------------------------------------------------
    pub unsafe fn paint_settings(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let (w, h) = (rc.right, rc.bottom);
        let g = gp_graphics(hdc);
        gp_round_rect(g, rc, 0, Some(C_BG), None, 0.0);
        self.settings_hits.clear();
        draw_text(hdc, "设置", RECT { left: s(28), top: s(20), right: w - s(28), bottom: s(60) }, C_TEXT, self.fonts.page25, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        let card = RECT { left: s(28), top: s(76), right: w - s(28), bottom: h - s(24) };
        gp_round_rect(g, card, s(16), Some(C_CARD), Some(C_BORDER), s(1) as f32);

        // Checkbox row: autostart
        let cb = RECT { left: card.left + s(22), top: card.top + s(22), right: card.left + s(44), bottom: card.top + s(44) };
        let act = Action::ToggleAutostart;
        let hov = self.settings_hover.as_ref() == Some(&act);
        if self.autostart {
            gp_round_rect(g, cb, s(6), Some(C_ACCENT), None, 0.0);
            gp_line(g, (cb.left + s(5)) as f32, (cb.top + s(11)) as f32, (cb.left + s(9)) as f32, (cb.top + s(15)) as f32, C_WHITE, s(2).max(1) as f32);
            gp_line(g, (cb.left + s(9)) as f32, (cb.top + s(15)) as f32, (cb.left + s(17)) as f32, (cb.top + s(7)) as f32, C_WHITE, s(2).max(1) as f32);
        } else {
            gp_round_rect(g, cb, s(6), Some(if hov { C_SOFT } else { C_CARD }), Some(rgb(0xD8, 0xC6, 0xB2)), 1.5 * scale);
        }
        draw_text(hdc, "开机自动启动", RECT { left: cb.right + s(12), top: cb.top - s(2), right: card.right - s(22), bottom: cb.bottom + s(2) }, C_TEXT, self.fonts.body16, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let hit_r = RECT { left: card.left + s(10), top: cb.top - s(10), right: card.right - s(10), bottom: cb.bottom + s(10) };
        self.settings_hits.push((hit_r, act));
        let desc = "登录 Windows 后自动打开 Argos 翻译；仅写入当前用户启动项，不安装后台服务。";
        let desc_lines = wrap_lines(hdc, desc, self.fonts.body14, card.right - card.left - s(44));
        draw_wrapped(hdc, &desc_lines, card.left + s(22), cb.bottom + s(12), card.right - card.left - s(44), s(22), C_MUTED, self.fonts.body14);

        // Divider
        let div_y = card.top + s(116);
        gp_line(g, (card.left + s(22)) as f32, div_y as f32, (card.right - s(22)) as f32, div_y as f32, C_BORDER, s(1).max(1) as f32);

        // Hotkey row: selection translation shortcut
        let row_y = card.top + s(132);
        draw_text(hdc, "划词翻译快捷键", RECT { left: card.left + s(22), top: row_y, right: card.right - s(240), bottom: row_y + s(40) }, C_TEXT, self.fonts.body16, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let hk_w = s(196);
        let hk_rc = RECT { left: card.right - s(22) - hk_w, top: row_y, right: card.right - s(22), bottom: row_y + s(40) };
        let hov_hk = self.settings_hover.as_ref() == Some(&Action::HotkeyCapture);
        let hk_label = if self.hotkey_capturing { "请按下组合键…".to_string() } else { self.hotkey_label() };
        gp_round_rect(
            g,
            hk_rc,
            s(10),
            Some(if self.hotkey_capturing { C_ACCENT_SOFT } else if hov_hk { C_SOFT_HOVER } else { C_SOFT }),
            Some(if self.hotkey_capturing { C_ACCENT } else { C_BORDER_STRONG }),
            s(1) as f32,
        );
        draw_text(hdc, &hk_label, hk_rc, if self.hotkey_capturing { C_ACCENT_DARK } else { C_TITLE }, self.fonts.body15s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.settings_hits.push((hk_rc, Action::HotkeyCapture));

        let restore_label = "恢复默认";
        let restore_w = (measure(hdc, restore_label, self.fonts.body14) + s(26)).max(s(78));
        let restore_rc = RECT { left: hk_rc.left - s(8) - restore_w, top: row_y + s(4), right: hk_rc.left - s(8), bottom: row_y + s(36) };
        let hov_restore = self.settings_hover.as_ref() == Some(&Action::HotkeyReset);
        if hov_restore {
            gp_round_rect(g, restore_rc, s(8), Some(C_SOFT), None, 0.0);
        }
        draw_text(hdc, restore_label, restore_rc, C_MUTED, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.settings_hits.push((restore_rc, Action::HotkeyReset));

        // Done button (compute before hint/error so the error line stays clear)
        let label = "完成";
        let bw = (measure(hdc, label, self.fonts.body15s) + s(44)).max(s(88));
        let brc = RECT { left: card.right - s(22) - bw, top: card.bottom - s(20) - s(40), right: card.right - s(22), bottom: card.bottom - s(20) };

        let hint = if self.hotkey_capturing {
            "请按下新的组合键（需包含 Ctrl 或 Alt），按 Esc 取消。"
        } else {
            "默认 Alt + X，两键相邻、左手操作舒适；点击按钮可自定义，建议避开常用快捷键。"
        };
        let hint_y = row_y + s(52);
        let hint_lines = wrap_lines(hdc, hint, self.fonts.body14, card.right - card.left - s(44));
        draw_wrapped(hdc, &hint_lines, card.left + s(22), hint_y, card.right - card.left - s(44), s(22), C_MUTED, self.fonts.body14);
        if !self.hotkey_error.is_empty() {
            let err_y = hint_y + (hint_lines.len().max(1) as i32) * s(22) + s(2);
            let err_rc = RECT { left: card.left + s(22), top: err_y, right: brc.left - s(12), bottom: err_y + s(22) };
            draw_text(hdc, &self.hotkey_error, err_rc, C_ACCENT_DARK, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }

        let hovb = self.settings_hover.as_ref() == Some(&Action::SettingsDone);
        gp_round_rect(g, brc, s(10), Some(if hovb { C_ACCENT_DARK } else { C_ACCENT }), None, 0.0);
        draw_text(hdc, label, brc, C_WHITE, self.fonts.body15s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.settings_hits.push((brc, Action::SettingsDone));
        gp_release(g);
    }

    fn table_columns(&self, inner_w: i32) -> (i32, [i32; 6]) {
        let c1 = self.s(108);
        let c4 = self.s(122);
        let c5 = self.s(122);
        let c0 = (inner_w - c1 * 3 - c4 - c5).max(self.s(160));
        (c0, [0, c0, c0 + c1, c0 + c1 * 2, c0 + c1 * 3, c0 + c1 * 3 + c4])
    }

    // -----------------------------------------------------------------------
    // Manage packages window
    // -----------------------------------------------------------------------
    pub unsafe fn paint_manage(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let (w, h) = (rc.right, rc.bottom);
        let g = gp_graphics(hdc);
        gp_round_rect(g, rc, 0, Some(C_BG), None, 0.0);
        self.manage_hits.clear();
        draw_text(hdc, "语言包管理", RECT { left: s(28), top: s(18), right: w - s(28), bottom: s(56) }, C_TEXT, self.fonts.page25, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text(hdc, "查看或卸载已安装的离线翻译语言包，也可以安装新的语言包。", RECT { left: s(28), top: s(56), right: w - s(28), bottom: s(82) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        // Header buttons
        let dl_label = "下载语言包";
        let dl_w = measure(hdc, dl_label, self.fonts.body15s) + s(44);
        let dl_rc = RECT { left: w - s(28) - dl_w, top: s(22), right: w - s(28), bottom: s(62) };
        let hovdl = is_hover(self, &Action::ManageDownload);
        gp_round_rect(g, dl_rc, s(10), Some(if hovdl { C_ACCENT_DARK } else { C_ACCENT }), None, 0.0);
        draw_text(hdc, dl_label, dl_rc, C_WHITE, self.fonts.body15s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.manage_hits.push((dl_rc, Action::ManageDownload));
        let loc_label = "安装本地语言包";
        let loc_w = measure(hdc, loc_label, self.fonts.body15) + s(36);
        let loc_rc = RECT { left: dl_rc.left - s(10) - loc_w, top: s(22), right: dl_rc.left - s(10), bottom: s(62) };
        let hovloc = is_hover(self, &Action::ManageInstallLocal);
        gp_round_rect(g, loc_rc, s(10), if hovloc { Some(C_SOFT) } else { None }, Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, loc_label, loc_rc, C_TITLE, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.manage_hits.push((loc_rc, Action::ManageInstallLocal));

        // Table card
        let hint_y = h - s(32);
        let card = RECT { left: s(28), top: s(100), right: w - s(28), bottom: hint_y - s(10) };
        gp_round_rect(g, card, s(16), Some(C_CARD), Some(C_BORDER), s(1) as f32);
        let x0 = card.left + s(14);
        let inner_w = (card.right - s(14)) - x0;
        let (_, cols) = self.table_columns(inner_w);
        // card header
        let chy = card.top + s(12);
        draw_text(hdc, "已安装的语言包", RECT { left: x0, top: chy, right: x0 + s(220), bottom: chy + s(26) }, C_TITLE, self.fonts.card17, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let hw = measure(hdc, "已安装的语言包", self.fonts.card17);
        draw_text(hdc, &format!("共 {} 个", self.installed.len()), RECT { left: x0 + hw + s(12), top: chy, right: x0 + hw + s(160), bottom: chy + s(26) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        let head_y = card.top + s(12) + s(26) + s(10);
        let head_h = s(46);
        gp_round_rect(g, RECT { left: x0, top: head_y, right: x0 + inner_w, bottom: head_y + head_h }, s(10), Some(C_TABLE_HEAD), None, 0.0);
        let headers = ["语言包", "源语言", "目标语言", "版本", "说明", "操作"];
        for (i, title) in headers.iter().enumerate() {
            let cell = RECT { left: x0 + cols[i] + s(12), top: head_y, right: x0 + cols[i] + s(12) + s(110), bottom: head_y + head_h };
            draw_text(hdc, title, cell, C_BTN_TEXT, self.fonts.body14s, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
        let rows_top = head_y + head_h;
        let view = RECT { left: x0, top: rows_top, right: x0 + inner_w, bottom: card.bottom - s(6) };
        let view_h = (view.bottom - view.top).max(0);
        self.manage_view_h = view_h;
        let row_h = s(56);
        let installed = self.installed.clone();
        let content_h = installed.len() as i32 * row_h;
        self.manage_content_h = content_h;
        let max_scroll = (content_h - view_h).max(0);
        if self.manage_scroll > max_scroll { self.manage_scroll = max_scroll; }
        let scroll = self.manage_scroll;

        let dc = SaveDC(hdc);
        let _ = IntersectClipRect(hdc, view.left, view.top, view.right, view.bottom);
        if installed.is_empty() {
            draw_text(hdc, "暂未安装任何语言包", RECT { left: view.left, top: view.top + s(30), right: view.right, bottom: view.top + s(60) }, C_MUTED, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        }
        for (idx, p) in installed.iter().enumerate() {
            let ry = rows_top + idx as i32 * row_h - scroll;
            if ry + row_h <= rows_top || ry >= view.bottom { continue; }
            let fname = self.lang_name(&p.from_code);
            let tname = self.lang_name(&p.to_code);
            let texts = [format!("{} → {}", fname, tname), fname.clone(), tname.clone(), p.version.clone()];
            for (i, txt) in texts.iter().enumerate() {
                let cell = RECT { left: x0 + cols[i] + s(12), top: ry, right: x0 + cols[i] + cols[if i == 0 { 1 } else { i + 1 }] - s(6), bottom: ry + row_h };
                let color = if i == 0 { C_TITLE } else { C_TEXT };
                let font = if i == 0 { self.fonts.body15s } else { self.fonts.body15 };
                draw_text(hdc, txt, cell, color, font, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            }
            // 查看说明
            let readme_act = Action::ManageReadme(idx);
            let rb = RECT { left: x0 + cols[4] + s(10), top: ry + (row_h - s(30)) / 2, right: x0 + cols[4] + s(10) + s(104), bottom: ry + (row_h - s(30)) / 2 + s(30) };
            let hovr = self.manage_hover.as_ref() == Some(&readme_act);
            gp_round_rect(g, rb, s(9), Some(if hovr { C_SOFT_HOVER } else { C_SOFT }), Some(rgb(0xEA, 0xDC, 0xC9)), s(1) as f32);
            draw_text(hdc, "查看说明", rb, C_BTN_TEXT, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.manage_hits.push((rb, readme_act));
            // 卸载
            let un_act = Action::ManageUninstall(idx);
            let ub = RECT { left: x0 + cols[5] + (cols[5].min(inner_w - cols[5]) - s(48)) / 2, top: ry + (row_h - s(32)) / 2, right: 0, bottom: 0 };
            let _ = ub;
            let uw = s(56);
            let ubtn = RECT { left: x0 + cols[5] + (s(122) - uw) / 2, top: ry + (row_h - s(32)) / 2, right: x0 + cols[5] + (s(122) - uw) / 2 + uw, bottom: ry + (row_h - s(32)) / 2 + s(32) };
            let hovu = self.manage_hover.as_ref() == Some(&un_act);
            gp_round_rect(g, ubtn, s(10), Some(if hovu { C_DANGER_BORDER } else { C_DANGER_BG }), Some(C_DANGER_BORDER), s(1) as f32);
            draw_text(hdc, "卸载", ubtn, C_ACCENT_DARK, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.manage_hits.push((ubtn, un_act));
            // row separator
            gp_line(g, view.left as f32, (ry + row_h) as f32, view.right as f32, (ry + row_h) as f32, C_BORDER, s(1).max(1) as f32);
        }
        RestoreDC(hdc, dc);
        draw_scrollbar(g, view, content_h, view_h, scroll, &s);

        draw_text(hdc, "提示：语言包安装后即可离线翻译；卸载语言包不会影响你的翻译历史。", RECT { left: s(28), top: hint_y, right: w - s(28), bottom: h - s(8) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        gp_release(g);
    }

    fn filtered_download_indices(&self) -> Vec<usize> {
        let q = self.dl_query.trim().to_lowercase();
        self.available.iter().enumerate().filter_map(|(i, p)| {
            if q.is_empty() { return Some(i); }
            let fname = lang_display_code(&p.from_code, &p.from_name).to_lowercase();
            let tname = lang_display_code(&p.to_code, &p.to_name).to_lowercase();
            let hay = format!("{} {} {} {} {} {}", fname, tname, p.from_code, p.to_code, p.from_name, p.to_name).to_lowercase();
            if hay.contains(&q) { Some(i) } else { None }
        }).collect()
    }
    fn is_available_installed(&self, p: &PackageInfo) -> bool {
        self.installed.iter().any(|x| x.from_code == p.from_code && x.to_code == p.to_code)
    }

    // -----------------------------------------------------------------------
    // Download packages window
    // -----------------------------------------------------------------------
    pub unsafe fn paint_download(&mut self, hdc: HDC, rc: RECT) {
        let scale = self.scale; let s = move |v: i32| (v as f32 * scale).round() as i32;
        let (w, h) = (rc.right, rc.bottom);
        let g = gp_graphics(hdc);
        gp_round_rect(g, rc, 0, Some(C_BG), None, 0.0);
        self.download_hits.clear();
        draw_text(hdc, "下载语言包", RECT { left: s(28), top: s(18), right: w - s(28), bottom: s(56) }, C_TEXT, self.fonts.page25, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text(hdc, "从 Argos 官方语言包仓库获取更多语言，安装后即可离线使用（需要联网）。", RECT { left: s(28), top: s(56), right: w - s(220), bottom: s(82) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        // Refresh button
        let rf_label = "刷新列表";
        let rf_w = measure(hdc, rf_label, self.fonts.body15) + s(36);
        let rf_rc = RECT { left: w - s(28) - rf_w, top: s(22), right: w - s(28), bottom: s(62) };
        let hovrf = is_hover(self, &Action::DownloadRefresh);
        gp_round_rect(g, rf_rc, s(10), if hovrf { Some(C_SOFT) } else { None }, Some(C_BORDER_STRONG), s(1) as f32);
        draw_text(hdc, rf_label, rf_rc, if self.dl_loading { C_MUTED } else { C_TITLE }, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        self.download_hits.push((rf_rc, Action::DownloadRefresh));

        // Search field backdrop + count
        let search_w = w - s(28) - s(28) - s(180) - s(12);
        let search_rc = RECT { left: s(28), top: s(97), right: s(28) + search_w, bottom: s(97) + s(42) };
        gp_round_rect(g, search_rc, s(11), Some(C_CARD), Some(C_BORDER_STRONG), s(1) as f32);
        let total = self.available.len();
        let filtered = self.filtered_download_indices();
        let count_text = if self.dl_loading && !self.dl_loaded {
            "正在加载…".to_string()
        } else if !self.dl_error.is_empty() && !self.dl_loaded {
            "加载失败".to_string()
        } else if !self.dl_query.trim().is_empty() {
            format!("共 {} 个，筛选出 {} 个", total, filtered.len())
        } else {
            format!("共 {} 个可用语言包", total)
        };
        draw_text(hdc, &count_text, RECT { left: search_rc.right + s(12), top: search_rc.top, right: w - s(28), bottom: search_rc.bottom }, C_MUTED, self.fonts.body14, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        // Table card
        let hint_y = h - s(32);
        let card = RECT { left: s(28), top: s(150), right: w - s(28), bottom: hint_y - s(8) };
        gp_round_rect(g, card, s(16), Some(C_CARD), Some(C_BORDER), s(1) as f32);
        let x0 = card.left + s(14);
        let inner_w = (card.right - s(14)) - x0;
        let (_, cols) = self.table_columns(inner_w);
        let head_y = card.top + s(12);
        let head_h = s(46);
        gp_round_rect(g, RECT { left: x0, top: head_y, right: x0 + inner_w, bottom: head_y + head_h }, s(10), Some(C_TABLE_HEAD), None, 0.0);
        let headers = ["语言包", "源语言", "目标语言", "版本", "说明", "操作"];
        for (i, title) in headers.iter().enumerate() {
            let cell = RECT { left: x0 + cols[i] + s(12), top: head_y, right: x0 + cols[i] + s(12) + s(110), bottom: head_y + head_h };
            draw_text(hdc, title, cell, C_BTN_TEXT, self.fonts.body14s, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
        let rows_top = head_y + head_h;
        let view = RECT { left: x0, top: rows_top, right: x0 + inner_w, bottom: card.bottom - s(6) };
        let view_h = (view.bottom - view.top).max(0);
        self.download_view_h = view_h;

        if (self.dl_loading && !self.dl_loaded) || (!self.dl_error.is_empty() && !self.dl_loaded) {
            self.download_content_h = 0;
            self.download_scroll = 0;
            if self.dl_loading {
                draw_text(hdc, "正在获取语言包列表，请稍候…", RECT { left: view.left, top: view.top + s(40), right: view.right, bottom: view.top + s(70) }, C_MUTED, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            } else {
                let msg = "获取语言包列表失败，请检查网络连接后重试。";
                draw_text(hdc, msg, RECT { left: view.left + s(20), top: view.top + s(36), right: view.right - s(20), bottom: view.top + s(64) }, C_MUTED, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                let rl = "重新加载";
                let rw = measure(hdc, rl, self.fonts.body15s) + s(44);
                let mid = (view.left + view.right) / 2;
                let rb = RECT { left: mid - rw / 2, top: view.top + s(76), right: mid + rw / 2, bottom: view.top + s(116) };
                let hov = is_hover(self, &Action::DownloadRetry);
                gp_round_rect(g, rb, s(10), Some(if hov { C_ACCENT_DARK } else { C_ACCENT }), None, 0.0);
                draw_text(hdc, rl, rb, C_WHITE, self.fonts.body15s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
                self.download_hits.push((rb, Action::DownloadRetry));
            }
            draw_text(hdc, "提示：列表优先读取本地缓存；需要获取最新语言包时点击右上角“刷新列表”。", RECT { left: s(28), top: hint_y, right: w - s(28), bottom: h - s(8) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            gp_release(g);
            return;
        }

        let row_h = s(56);
        let content_h = filtered.len() as i32 * row_h;
        self.download_content_h = content_h;
        let max_scroll = (content_h - view_h).max(0);
        if self.download_scroll > max_scroll { self.download_scroll = max_scroll; }
        let scroll = self.download_scroll;
        let dc = SaveDC(hdc);
        let _ = IntersectClipRect(hdc, view.left, view.top, view.right, view.bottom);
        if filtered.is_empty() {
            draw_text(hdc, "没有找到匹配的语言包", RECT { left: view.left, top: view.top + s(30), right: view.right, bottom: view.top + s(60) }, C_MUTED, self.fonts.body15, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
        }
        for (row_idx, &pkg_idx) in filtered.iter().enumerate() {
            let ry = rows_top + row_idx as i32 * row_h - scroll;
            if ry + row_h <= rows_top || ry >= view.bottom { continue; }
            let pkg = self.available[pkg_idx].clone();
            let fname = lang_display_code(&pkg.from_code, &pkg.from_name);
            let tname = lang_display_code(&pkg.to_code, &pkg.to_name);
            let texts = [format!("{} → {}", fname, tname), fname.clone(), tname.clone(), pkg.version.clone()];
            for (i, txt) in texts.iter().enumerate() {
                let cell = RECT { left: x0 + cols[i] + s(12), top: ry, right: x0 + cols[i] + cols[if i == 0 { 1 } else { i + 1 }] - s(6), bottom: ry + row_h };
                let color = if i == 0 { C_TITLE } else { C_TEXT };
                let font = if i == 0 { self.fonts.body15s } else { self.fonts.body15 };
                draw_text(hdc, txt, cell, color, font, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            }
            // 查看说明
            let readme_act = Action::DownloadReadme(pkg_idx);
            let rb = RECT { left: x0 + cols[4] + s(10), top: ry + (row_h - s(30)) / 2, right: x0 + cols[4] + s(10) + s(104), bottom: ry + (row_h - s(30)) / 2 + s(30) };
            let hovr = self.download_hover.as_ref() == Some(&readme_act);
            gp_round_rect(g, rb, s(9), Some(if hovr { C_SOFT_HOVER } else { C_SOFT }), Some(rgb(0xEA, 0xDC, 0xC9)), s(1) as f32);
            draw_text(hdc, "查看说明", rb, C_BTN_TEXT, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            self.download_hits.push((rb, readme_act));
            // 安装 / 已安装 / 安装中
            let cell_x = x0 + cols[5];
            let cell_w = s(122);
            if self.is_available_installed(&pkg) {
                draw_text(hdc, "已安装", RECT { left: cell_x, top: ry, right: cell_x + cell_w, bottom: ry + row_h }, C_GREEN, self.fonts.body14s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            } else if self.installing.as_ref().map(|(a, b)| *a == pkg.from_code && *b == pkg.to_code).unwrap_or(false) {
                draw_text(hdc, "安装中…", RECT { left: cell_x, top: ry, right: cell_x + cell_w, bottom: ry + row_h }, C_MUTED, self.fonts.body14, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
            } else {
                let iw = s(68);
                let ib = RECT { left: cell_x + (cell_w - iw) / 2, top: ry + (row_h - s(32)) / 2, right: cell_x + (cell_w + iw) / 2, bottom: ry + (row_h - s(32)) / 2 + s(32) };
                let act = Action::DownloadInstall(pkg_idx);
                let hov = self.download_hover.as_ref() == Some(&act);
                let disabled = self.installing.is_some();
                gp_round_rect(g, ib, s(9), Some(if disabled { C_COUNTER } else if hov { C_ACCENT_DARK } else { C_ACCENT }), None, 0.0);
                draw_text(hdc, "安装", ib, C_WHITE, self.fonts.body14s, DT_CENTER_ALIGN | DT_VCENTER | DT_SINGLELINE);
                if !disabled {
                    self.download_hits.push((ib, act));
                }
            }
            gp_line(g, view.left as f32, (ry + row_h) as f32, view.right as f32, (ry + row_h) as f32, C_BORDER, s(1).max(1) as f32);
        }
        RestoreDC(hdc, dc);
        draw_scrollbar(g, view, content_h, view_h, scroll, &s);

        draw_text(hdc, "提示：列表优先读取本地缓存；需要获取最新语言包时点击右上角“刷新列表”。", RECT { left: s(28), top: hint_y, right: w - s(28), bottom: h - s(8) }, C_MUTED, self.fonts.body14, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        gp_release(g);
    }
}

#[derive(Default, Clone)]
pub struct DictLine {
    pub segs: Vec<Seg>,
    pub rel_y: i32,
    pub h: i32,
    pub clickable_word: Option<String>,
}
#[derive(Default)]
pub struct PopupLayout {
    pub w: i32,
    pub header_h: i32,
    pub body_top: i32,
    pub source_lh: i32,
    pub trans_lh: i32,
    pub source_lines: Vec<String>,
    pub trans_lines: Vec<String>,
    pub speak_btn_rc: RECT,
    pub source_block_h: i32,
    pub trans_block_h: i32,
    pub trans_text: String,
    pub action_row_h: i32,
    pub trans_y: i32,
    pub action_y: i32,
    pub show_dict: bool,
    pub dict_top: i32,
    pub dict_h: i32,
    pub dict_layout: Vec<DictLine>,
    pub inner_w: i32,
    pub margin: i32,
    pub total_h: i32,
    pub empty_message: bool,
}