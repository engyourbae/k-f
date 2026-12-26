// Satu popup SVG untuk seluruh aplikasi, pengganti popup bawaan HP
export const icon = name => {
  const s = document.createElementNS('http://www.w3.org/2000/svg','svg'), u = document.createElementNS('http://www.w3.org/2000/svg','use');
  s.setAttribute('class','i big'); s.setAttribute('aria-hidden','true'); u.setAttribute('href','#'+name); s.append(u); return s;
};
export function popup(title, message, {symbol = 'star', yes = 'Oke', no = 'Batal'} = {}){
  return new Promise(res => {
    const d = document.createElement('dialog'), h = document.createElement('h3'), p = document.createElement('p'), row = document.createElement('div');
    h.textContent = title; p.textContent = message; row.className = 'grid2';
    const button = (text, ok) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = text; if(ok) b.className = 'on'; b.onclick = () => { d.close(); d.remove(); res(ok); }; return b; };
    row.append(button(no, false), button(yes, true));
    d.oncancel = () => { d.remove(); res(false); };
    d.append(icon(symbol), h, p, row); document.body.append(d); d.showModal();
  });
}
