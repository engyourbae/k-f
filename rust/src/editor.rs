//! Editor "Rapikan foto": kuas, tongkat, zoom, urungkan (dulu js/edit.js)
use crate::dom::*;
use crate::latar::*;
use js_sys::{Array, Function, Promise};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};

const DIRS: [(&str, f64, f64); 4] = [("atas", 0.0, -1.0), ("kiri", -1.0, 0.0), ("kanan", 1.0, 0.0), ("bawah", 0.0, 1.0)];
const HTML: &str = r##"<h3><svg class="i"><use href="#magic"/></svg> Rapikan foto</h3><div class="stage"><div class="stick" hidden></div><div class="grip" hidden></div><div class="ring" hidden></div></div>
<div class="tools">
<label>Bersihkan otomatis: <output id="pow">0</output><input type="range" id="auto" min="0" max="100" value="0"></label>
<div class="grid2"><label>Besar kuas<input type="range" id="brush" min="4" max="90" value="24"></label><label>Panjang tongkat<input type="range" id="len" min="0" max="160" value="70"></label></div>
<div class="grid3"><button data-m="erase" class="on">Hapus</button><button data-m="restore">Pulihkan</button><button data-m="pan">Geser</button>
<button data-a="out">Zoom −</button><button data-a="fit">Pas layar</button><button data-a="in">Zoom +</button>
<button data-a="dir">Arah tongkat: atas</button><button data-a="undo">Urungkan</button><button data-a="redo">Ulangi</button><button data-a="cancel">Batal</button><button data-a="save" class="on wide2">Simpan</button></div>
</div>"##;

struct Ed {
    d: JsValue, stage: JsValue, ring: JsValue, stick: JsValue, grip: JsValue,
    work: JsValue, x: JsValue, src: JsValue, soft: JsValue, tip: JsValue, base: JsValue,
    w: f64, h: f64, scale: f64, tx: f64, ty: f64, fit: f64, dir: usize, mode: String,
    last: Option<(f64, f64)>, pinch: Option<(f64, f64, f64)>, jari: Vec<(f64, (f64, f64))>,
    undo: Vec<JsValue>, redo: Vec<JsValue>, draf: JsValue, tunda: JsValue,
}
type S = Rc<RefCell<Ed>>;

fn q(d: &JsValue, s: &str) -> JsValue { call(d, "querySelector", &[s.into()]) }
fn nilai(d: &JsValue, s: &str) -> f64 { get(&q(d, s), "value").as_string().and_then(|v| v.parse().ok()).unwrap_or(0.0) }
fn num(o: &JsValue, k: &str) -> f64 { get(o, k).as_f64().unwrap_or(0.0) }
fn gaya(o: &JsValue, k: &str, v: String) { set(&get(o, "style"), k, v.as_str()); }
fn komposit(x: &JsValue, v: &str) { set(x, "globalCompositeOperation", v); }
fn bersih(x: &JsValue, w: f64, h: f64) { call(x, "clearRect", &[0.into(), 0.into(), w.into(), h.into()]); }
fn nanti(ms: i32, f: impl FnMut(JsValue) + 'static) -> JsValue { call(&js_sys::global(), "setTimeout", &[cb(f), ms.into()]) }
fn batal(t: &JsValue) { call(&js_sys::global(), "clearTimeout", &[t.clone()]); }

impl Ed {
    fn tampil(&self) { gaya(&self.work, "transform", format!("translate({}px,{}px) scale({})", self.tx, self.ty, self.scale)); }
    fn pas_layar(&mut self) {
        let (sw, sh) = (num(&self.stage, "clientWidth"), num(&self.stage, "clientHeight"));
        self.scale = (sw / self.w).min(sh / self.h);
        self.fit = self.scale;
        self.tx = (sw - self.w * self.scale) / 2.0;
        self.ty = (sh - self.h * self.scale) / 2.0;
        self.tampil();
    }
    fn zoom(&mut self, faktor: f64, cx: f64, cy: f64) {
        let next = (self.scale * faktor).max(self.fit * 0.7).min(self.fit * 10.0);
        let f = next / self.scale;
        self.tx = cx - (cx - self.tx) * f;
        self.ty = cy - (cy - self.ty) * f;
        self.scale = next;
        self.tampil();
    }
    fn tengah(&self) -> (f64, f64) { (num(&self.stage, "clientWidth") / 2.0, num(&self.stage, "clientHeight") / 2.0) }
    fn lokal(&self, e: &JsValue) -> (f64, f64) {
        let r = call(&self.stage, "getBoundingClientRect", &[]);
        (num(e, "clientX") - num(&r, "left"), num(e, "clientY") - num(&r, "top"))
    }
    fn ujung(&self, p: (f64, f64)) -> (f64, f64) {
        let len = nilai(&self.d, "#len");
        (p.0 + DIRS[self.dir].1 * len, p.1 + DIRS[self.dir].2 * len)
    }
    fn kursor(&self, p: Option<(f64, f64)>) {
        let (len, kuas) = (nilai(&self.d, "#len"), nilai(&self.d, "#brush"));
        set(&self.ring, "hidden", p.is_none());
        for n in [&self.stick, &self.grip] { set(n, "hidden", p.is_none() || len == 0.0); }
        let Some(p) = p else { return };
        let t = self.ujung(p);
        for (k, v) in [("left", t.0), ("top", t.1), ("width", kuas), ("height", kuas)] { gaya(&self.ring, k, format!("{v}px")); }
        for n in [&self.grip, &self.stick] { gaya(n, "left", format!("{}px", p.0)); gaya(n, "top", format!("{}px", p.1)); }
        gaya(&self.stick, "width", format!("{}px", (len - kuas / 2.0).max(0.0)));
        gaya(&self.stick, "transform", format!("rotate({}rad)", (t.1 - p.1).atan2(t.0 - p.0)));
    }
    fn contoh(&self) {
        let (c, len) = (self.tengah(), nilai(&self.d, "#len"));
        self.kursor(Some((c.0 - DIRS[self.dir].1 * len / 2.0, c.1 - DIRS[self.dir].2 * len / 2.0)));
    }
    /// Satu cap kuas di posisi layar p (ujung tongkat)
    fn cap(&self, p: (f64, f64)) {
        let t = self.ujung(p);
        let (px, py, r) = ((t.0 - self.tx) / self.scale, (t.1 - self.ty) / self.scale, nilai(&self.d, "#brush") / 2.0 / self.scale);
        let (size, l, a) = (r * 2.0, px - r, py - r);
        if self.mode == "restore" {
            // ambil potongan kecil foto asli saja, lalu bentuk sesuai kuas
            let tc = call(&self.tip, "getContext", &["2d".into()]);
            komposit(&tc, "source-over");
            bersih(&tc, 128.0, 128.0);
            let k = 128.0 / size;
            call(&tc, "setTransform", &[k.into(), 0.into(), 0.into(), k.into(), (-l * k).into(), (-a * k).into()]);
            call(&tc, "drawImage", &[self.src.clone(), 0.into(), 0.into()]);
            call(&tc, "setTransform", &[1.into(), 0.into(), 0.into(), 1.into(), 0.into(), 0.into()]);
            komposit(&tc, "destination-in");
            call(&tc, "drawImage", &[self.soft.clone(), 0.into(), 0.into()]);
            gambar(&self.x, &self.tip, l, a, size, size);
        } else {
            komposit(&self.x, "destination-out");
            gambar(&self.x, &self.soft, l, a, size, size);
            komposit(&self.x, "source-over");
        }
    }
    fn dua(&self) -> (f64, f64, f64) {
        let (a, b) = (self.jari[0].1, self.jari[1].1);
        ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (a.0 - b.0).hypot(a.1 - b.1).max(1.0))
    }
    fn ganti(&self, c: &JsValue) {
        bersih(&self.x, self.w, self.h);
        call(&self.x, "drawImage", &[c.clone(), 0.into(), 0.into()]);
    }
    fn potret(&mut self) {
        self.redo.clear();
        self.undo.push(salin(&self.work, self.w, self.h));
        if self.undo.len() > 5 { self.undo.remove(0); }
    }
    fn nol(&mut self) {
        self.base = JsValue::UNDEFINED;
        set(&q(&self.d, "#auto"), "value", 0);
        set(&q(&self.d, "#pow"), "textContent", 0);
    }
    fn turun(&mut self, e: &JsValue) {
        let id = num(e, "pointerId");
        call(&self.stage, "setPointerCapture", &[id.into()]);
        let p = self.lokal(e);
        self.jari.retain(|j| j.0 != id);
        self.jari.push((id, p));
        if self.jari.len() == 2 {
            // batalkan goresan tak sengaja
            if self.last.is_some() && self.mode != "pan" { if let Some(c) = self.undo.pop() { self.ganti(&c); } }
            self.last = None;
            self.kursor(None);
            self.pinch = Some(self.dua());
            return;
        }
        if self.jari.len() > 2 { return; }
        self.last = Some(p);
        if self.mode == "pan" { return; }
        self.potret();
        self.nol();
        self.cap(p);
        self.kursor(Some(p));
    }
    fn gerak(&mut self, e: &JsValue) {
        let id = num(e, "pointerId");
        let p = self.lokal(e);
        let Some(j) = self.jari.iter_mut().find(|j| j.0 == id) else { return };
        j.1 = p;
        if let Some(lama) = self.pinch.filter(|_| self.jari.len() >= 2) {
            let now = self.dua();
            self.tx += now.0 - lama.0;
            self.ty += now.1 - lama.1;
            self.zoom(now.2 / lama.2, now.0, now.1);
            self.pinch = Some(now);
            return;
        }
        let Some(a) = self.last else { return };
        if self.mode == "pan" {
            self.tx += p.0 - a.0;
            self.ty += p.1 - a.1;
            self.tampil();
        } else {
            let steps = ((p.0 - a.0).hypot(p.1 - a.1) / (nilai(&self.d, "#brush") / 8.0)).ceil().max(1.0) as u32;
            for i in 1..=steps {
                let f = i as f64 / steps as f64;
                self.cap((a.0 + (p.0 - a.0) * f, a.1 + (p.1 - a.1) * f));
            }
            self.kursor(Some(p));
        }
        self.last = Some(p);
    }
    fn angkat(&mut self, e: &JsValue) {
        let id = num(e, "pointerId");
        self.jari.retain(|j| j.0 != id);
        self.pinch = None;
        self.last = None;
        self.kursor(None);
    }
}

/// Draf disimpan otomatis supaya editan tidak hilang kalau aplikasi ditutup
fn draf(s: &S, on: &Function) {
    batal(&s.borrow().draf);
    let (s2, on) = (s.clone(), on.clone());
    let t = nanti(2500, move |_| {
        let (d, work) = { let e = s2.borrow(); (e.d.clone(), e.work.clone()) };
        let on = on.clone();
        let simpan = cb(move |b| { if get(&d, "isConnected").is_truthy() { let _ = on.call1(&JsValue::NULL, &b); } });
        call(&work, "toBlob", &[simpan, "image/png".into()]);
    });
    s.borrow_mut().draf = t;
}

fn tutup(s: &S, simpan: bool, selesai: &Function) {
    let (d, stage, work, src, w, h, ts) = {
        let mut e = s.borrow_mut();
        batal(&e.draf);
        batal(&e.tunda);
        (e.d.clone(), e.stage.clone(), e.work.clone(), e.src.clone(), e.w, e.h, {
            // lepas kanvas supaya memori langsung bebas
            e.undo.clear(); e.redo.clear(); e.base = JsValue::UNDEFINED;
            (e.tip.clone(), e.soft.clone())
        })
    };
    // putus semua handler supaya closure bisa dibuang
    for k in ["onpointerdown", "onpointermove", "onpointerup", "onpointercancel"] { set(&stage, k, JsValue::NULL); }
    for k in ["onpointerdown", "onpointerup", "onchange", "onclick", "oncancel"] { set(&d, k, JsValue::NULL); }
    for n in ["#auto", "#brush", "#len"] { let el = q(&d, n); set(&el, "oninput", JsValue::NULL); set(&el, "onchange", JsValue::NULL); }
    for c in [ts.0, ts.1] { set(&c, "width", 0); }
    let selesai = selesai.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let mut out = work.clone();
        // Warna selalu diambil dari foto asli, editan hanya menentukan bagian yang terlihat
        if simpan && src.is_object() {
            out = salin(&src, w, h);
            let o = konteks(&out);
            komposit(&o, "destination-in");
            call(&o, "drawImage", &[work, 0.into(), 0.into()]);
        }
        let blob = if simpan { png(&out).await.unwrap_or(JsValue::NULL) } else { JsValue::NULL };
        call(&d, "remove", &[]);
        let _ = selesai.call1(&JsValue::NULL, &blob);
    });
}

#[wasm_bindgen]
pub async fn open_editor(potongan: JsValue, asli: JsValue, on_draft: Function) -> Result<JsValue, JsValue> {
    let work = kanvas_dari(&potongan, 2048.0).await?;
    let (w, h) = ukuran(&work);
    // Foto asli disamakan ukurannya persis dengan hasil potongan
    let src = if asli.is_truthy() { salin(&kanvas_dari(&asli, 2048.0).await?, w, h) } else { JsValue::UNDEFINED };
    let (soft, tip) = (kanvas(128.0, 128.0), kanvas(128.0, 128.0));
    let sc = call(&soft, "getContext", &["2d".into()]);
    let fade = call(&sc, "createRadialGradient", &[64.into(), 64.into(), 0.into(), 64.into(), 64.into(), 64.into()]);
    for (at, c) in [(0.0, "#000"), (0.65, "#000"), (1.0, "rgba(0,0,0,0)")] { call(&fade, "addColorStop", &[at.into(), c.into()]); }
    set(&sc, "fillStyle", fade);
    call(&sc, "fillRect", &[0.into(), 0.into(), 128.into(), 128.into()]);

    let d = el("dialog", &[("id", "edit".into()), ("innerHTML", HTML.into())], &[]);
    let stage = q(&d, ".stage");
    set(&work, "className", "cut");
    call(&stage, "prepend", &[work.clone()]);
    call(&get(&global("document"), "body"), "append", &[d.clone()]);
    if src.is_undefined() { set(&q(&d, "[data-m=restore]"), "disabled", true); }
    call(&d, "showModal", &[]);

    let s: S = Rc::new(RefCell::new(Ed {
        d: d.clone(), stage: stage.clone(), ring: q(&d, ".ring"), stick: q(&d, ".stick"), grip: q(&d, ".grip"),
        x: konteks(&work), work, src, soft, tip, base: JsValue::UNDEFINED,
        w, h, scale: 1.0, tx: 0.0, ty: 0.0, fit: 1.0, dir: 0, mode: "erase".into(),
        last: None, pinch: None, jari: Vec::new(), undo: Vec::new(), redo: Vec::new(),
        draf: JsValue::UNDEFINED, tunda: JsValue::UNDEFINED,
    }));
    s.borrow_mut().pas_layar();

    let pasang = |k: &str, f: fn(&mut Ed, &JsValue)| {
        let s = s.clone();
        set(&stage, k, cb(move |e| f(&mut s.borrow_mut(), &e)));
    };
    pasang("onpointerdown", Ed::turun);
    pasang("onpointermove", Ed::gerak);
    pasang("onpointerup", Ed::angkat);
    pasang("onpointercancel", Ed::angkat);

    // jangan menyimpan saat sedang menyapu
    let s2 = s.clone();
    set(&d, "onpointerdown", cb(move |_| batal(&s2.borrow().draf)));
    for k in ["onpointerup", "onchange"] {
        let (s2, on) = (s.clone(), on_draft.clone());
        set(&d, k, cb(move |_| draf(&s2, &on)));
    }
    for n in ["#brush", "#len"] {
        let (a, b) = (s.clone(), s.clone());
        set(&q(&d, n), "oninput", cb(move |_| a.borrow().contoh()));
        set(&q(&d, n), "onchange", cb(move |_| b.borrow().kursor(None)));
    }
    // Slider bersihkan otomatis: selalu dihitung dari gambar sebelum digeser
    let s2 = s.clone();
    set(&q(&d, "#auto"), "oninput", cb(move |e| {
        let v = get(&get(&e, "target"), "value").as_string().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
        let mut ed = s2.borrow_mut();
        set(&q(&ed.d, "#pow"), "textContent", v);
        if !ed.base.is_object() {
            ed.potret();
            ed.base = salin(&ed.work, ed.w, ed.h);
        }
        batal(&ed.tunda);
        let s3 = s2.clone();
        ed.tunda = nanti(120, move |_| {
            let ed = s3.borrow();
            if !ed.base.is_object() { return; }
            ed.ganti(&ed.base);
            if v > 0.0 {
                let k = (768.0 / ed.w.max(ed.h)).min(1.0);
                let m = salin(&ed.base, (ed.w * k).round(), (ed.h * k).round());
                let (px, mw, mh) = piksel(&m);
                let _ = tulis(&m, &saring_gumpalan(px, mw, mh, v), mw, mh);
                komposit(&ed.x, "destination-in");
                gambar(&ed.x, &m, 0.0, 0.0, ed.w, ed.h);
                komposit(&ed.x, "source-over");
            }
        });
    }));

    let janji = Promise::new(&mut |res, _| {
        let (s2, r) = (s.clone(), res.clone());
        set(&d, "oncancel", cb(move |e| { call(&e, "preventDefault", &[]); tutup(&s2, false, &r); }));
        let (s2, on) = (s.clone(), on_draft.clone());
        set(&d, "onclick", cb(move |e| {
            let b = call(&get(&e, "target"), "closest", &["button".into()]);
            if !b.is_object() { return draf(&s2, &on); }
            let data = get(&b, "dataset");
            let a = get(&data, "a").as_string().unwrap_or_default();
            if a == "save" || a == "cancel" { return tutup(&s2, a == "save", &res); }
            let mut ed = s2.borrow_mut();
            if let Some(m) = get(&data, "m").as_string() {
                ed.mode = m;
                for y in Array::from(&call(&ed.d, "querySelectorAll", &["[data-m]".into()])).iter() {
                    call(&get(&y, "classList"), "toggle", &["on".into(), (y == b).into()]);
                }
            } else if a == "in" || a == "out" {
                let c = ed.tengah();
                ed.zoom(if a == "in" { 1.5 } else { 1.0 / 1.5 }, c.0, c.1);
            } else if a == "fit" {
                ed.pas_layar();
            } else if a == "dir" {
                ed.dir = (ed.dir + 1) % DIRS.len();
                set(&b, "textContent", format!("Arah tongkat: {}", DIRS[ed.dir].0).as_str());
                ed.contoh();
                let s3 = s2.clone();
                nanti(900, move |_| { let ed = s3.borrow(); if ed.last.is_none() { ed.kursor(None); } });
            } else if a == "undo" || a == "redo" {
                batal(&ed.tunda);
                let ambil = if a == "undo" { ed.undo.pop() } else { ed.redo.pop() };
                if let Some(c) = ambil {
                    let kini = salin(&ed.work, ed.w, ed.h);
                    if a == "undo" { ed.redo.push(kini) } else { ed.undo.push(kini) }
                    ed.ganti(&c);
                }
                ed.nol();
            }
            drop(ed);
            draf(&s2, &on);
        }));
    });
    wasm_bindgen_futures::JsFuture::from(janji.unchecked_into::<Promise>()).await
}
