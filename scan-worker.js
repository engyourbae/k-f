// Pendeteksi tepi dokumen (OpenCV), berjalan di latar belakang
importScripts('https://cdn.jsdelivr.net/npm/@techstark/opencv-js@4.10.0-release.1/dist/opencv.js');
const ready = self.cv instanceof Promise ? self.cv.then(c => { self.cv = c; }) : new Promise(r => { if(self.cv.Mat) r(); else self.cv.onRuntimeInitialized = () => r(); });

function detect(image){
  const src = cv.matFromImageData(image), gray = new cv.Mat(), edge = new cv.Mat(), kernel = cv.Mat.ones(5,5,cv.CV_8U);
  cv.cvtColor(src, gray, cv.COLOR_RGBA2GRAY);
  cv.GaussianBlur(gray, gray, new cv.Size(5,5), 0);
  let best = null, bestArea = image.width*image.height*0.12;
  // dua cara dicoba: garis tepi, lalu pemisahan terang dan gelap
  for(const way of ['edge','light']){
    if(way === 'edge'){ cv.Canny(gray, edge, 40, 120); cv.dilate(edge, edge, kernel); }
    else { cv.threshold(gray, edge, 0, 255, cv.THRESH_BINARY + cv.THRESH_OTSU); cv.morphologyEx(edge, edge, cv.MORPH_CLOSE, kernel); }
    const list = new cv.MatVector(), tree = new cv.Mat();
    cv.findContours(edge, list, tree, cv.RETR_LIST, cv.CHAIN_APPROX_SIMPLE);
    for(let i = 0; i < list.size(); i++){
      const c = list.get(i), hull = new cv.Mat(), quad = new cv.Mat();
      cv.convexHull(c, hull);
      cv.approxPolyDP(hull, quad, 0.02*cv.arcLength(hull,true), true);
      const area = Math.abs(cv.contourArea(quad));
      // bingkai seukuran foto penuh bukan dokumen
      if(quad.rows === 4 && area > bestArea && area < image.width*image.height*0.98){
        bestArea = area;
        best = Array.from({length:4}, (_,k) => [quad.data32S[k*2], quad.data32S[k*2+1]]);
      }
      c.delete(); hull.delete(); quad.delete();
    }
    list.delete(); tree.delete();
    if(best) break;
  }
  [src,gray,edge,kernel].forEach(m => m.delete());
  if(!best) return null;
  const pick = f => best.reduce((a,b) => f(b) > f(a) ? b : a);
  return [p => -p[0]-p[1], p => p[0]-p[1], p => p[0]+p[1], p => p[1]-p[0]].map(pick);
}
onmessage = async ({data}) => {
  try{ await ready; postMessage({id:data.id, points:detect(data.image)}); }
  catch(e){ postMessage({id:data.id, points:null, error:String(e)}); }
};
