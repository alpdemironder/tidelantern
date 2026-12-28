"""Inline the wasm module and its loader into web/index.html, or with "app" the Android stand-in."""
import base64, pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent.parent
sheet = base64.b64encode((root / "web/pieces.webp").read_bytes()).decode()
PIECES = f"background-image:url(data:image/webp;base64,{sheet});"
if sys.argv[1:] == ["app"]:
    page = (root / "web/index.html").read_text()
    page = page.replace("/*PIECES*/", PIECES)
    fonts = (root / "android/fonts/fonts.css").read_text()
    page = re.sub(r'<link rel="stylesheet"[^>]*>', lambda _: f"<style>{fonts}</style>", page)
    # Phones that never update their WebView lack these two CSS shorthands.
    i = page.index("</style>\n</head>") if "</style>\n</head>" in page else page.rindex("</style>", 0, page.index("<body"))
    css = re.sub(r"(?<![-\w])inset:0(?=[;}])", "top:0;right:0;bottom:0;left:0", page[:i])
    css = re.sub(r"(?<![-\w])translate:([^ ;}]+) ([^;}]+)", r"transform:translate(\1,\2)", css)
    css = re.sub(r"(?<![-\w])translate:none", "transform:none", css)
    page = css + page[i:]
    page = page.replace("/*LOADER*/", (root / "android/shim.js").read_text()).replace("/*WASM*/", "")
    (root / "target/apk/assets").mkdir(parents=True, exist_ok=True)
    (root / "target/apk/assets/index.html").write_text(page)
    sys.exit()
js = (root / "target/web/tidelantern.js").read_text()
wasm = base64.b64encode((root / "target/web/tidelantern_bg.wasm").read_bytes()).decode()
page = (root / "web/index.html").read_text()
page = page.replace("/*PIECES*/", PIECES).replace("/*LOADER*/", js.replace("</script", "<\\/script")).replace("/*WASM*/", wasm)
out = root / "dist/index.html"
out.parent.mkdir(exist_ok=True)
out.write_text(page)
print(f"{out} {len(page) // 1024} KB")
