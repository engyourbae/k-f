# Pengunduh pribadi. Hanya untuk videomu sendiri atau yang diizinkan pemiliknya.
# pip install -U yt-dlp   lalu   python unduh.py   lalu buka http://127.0.0.1:8000
# MP3 butuh ffmpeg (Termux: pkg install python ffmpeg)
import os, tempfile, yt_dlp
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse, parse_qs, quote
HOSTS = ('youtube.com', 'youtu.be', 'tiktok.com', 'instagram.com')
PAGE = '''<meta name="viewport" content="width=device-width"><body style="font:18px sans-serif;padding:20px">
<h2>Unduh video</h2><form action="/get"><input name="u" placeholder="Tempel link" required style="width:100%;padding:12px">
<p><button name="t" value="mp4">Unduh MP4</button> <button name="t" value="mp3">Unduh MP3</button></p></form>'''

class H(BaseHTTPRequestHandler):
    def reply(self, code, body, kind='text/html; charset=utf-8', name=None):
        self.send_response(code)
        self.send_header('Content-Type', kind)
        self.send_header('Content-Length', str(len(body)))
        if name:
            self.send_header('Content-Disposition', "attachment; filename*=UTF-8''" + quote(name))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = urlparse(self.path)
        if path.path != '/get':
            return self.reply(200, PAGE.encode())
        q = parse_qs(path.query)
        url, kind = q.get('u', [''])[0], q.get('t', ['mp4'])[0]
        host = urlparse(url).hostname or ''
        if not url.startswith('https://') or not any(host == h or host.endswith('.' + h) for h in HOSTS):
            return self.reply(400, b'Link tidak didukung')
        with tempfile.TemporaryDirectory() as tmp:
            opts = {'outtmpl': tmp + '/%(title).60s.%(ext)s', 'noplaylist': True,
                    'format': 'bestaudio/best' if kind == 'mp3' else 'best[ext=mp4]/best'}
            if kind == 'mp3':
                opts['postprocessors'] = [{'key': 'FFmpegExtractAudio', 'preferredcodec': 'mp3'}]
            try:
                with yt_dlp.YoutubeDL(opts) as y:
                    y.download([url])
                name = os.listdir(tmp)[0]
                with open(os.path.join(tmp, name), 'rb') as f:
                    self.reply(200, f.read(), 'application/octet-stream', name)
            except Exception:
                self.reply(500, b'Gagal. Pastikan videonya publik dan yt-dlp terbaru.')

ThreadingHTTPServer(('127.0.0.1', 8000), H).serve_forever()
