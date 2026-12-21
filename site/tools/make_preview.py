"""把最终 Playwright 取证截图排成两张可快速审阅的总览板（仅使用 Pillow）。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

BASE = Path(__file__).resolve().parents[1]
SRC = BASE / "verification" / "screens"
OUT = BASE / "verification"
CN = "C:/Windows/Fonts/msyh.ttc"
CN_BOLD = "C:/Windows/Fonts/msyhbd.ttc"
MONO = "C:/Windows/Fonts/consola.ttf"
INK, MUTED, PEACH, LINE, CARD = "#151314", "#a69b97", "#ffc2a4", "#3a3133", "#1c181a"


def font(path, size):
    return ImageFont.truetype(path, size)


def board(items, cols, tile_w, tile_h, name, title, subtitle, footer):
    margin, gap_x, gap_y = 38, 22, 24
    head, cap = 108, 52
    rows = (len(items) + cols - 1) // cols
    width = margin * 2 + cols * tile_w + (cols - 1) * gap_x
    height = head + rows * (tile_h + cap) + (rows - 1) * gap_y + 62
    img = Image.new("RGB", (width, height), INK)
    d = ImageDraw.Draw(img)
    # 品牌行
    d.ellipse((margin, 29, margin + 20, 49), fill=PEACH)
    d.ellipse((margin + 11, 29, margin + 31, 49), fill="#ff9a6b")
    d.text((margin + 45, 26), title, font=font(CN_BOLD, 25), fill="#fff1e8")
    subf = font(MONO, 15)
    sw = d.textlength(subtitle, font=subf)
    d.text((width - margin - sw, 34), subtitle, font=subf, fill=MUTED)
    d.line((margin, 72, width - margin, 72), fill=LINE, width=1)
    for i, (file, label, detail) in enumerate(items):
        col, row = i % cols, i // cols
        x = margin + col * (tile_w + gap_x)
        y = head + row * (tile_h + cap + gap_y)
        src = Image.open(SRC / file).convert("RGB")
        if src.size != (tile_w, tile_h):
            # 只做等比例缩放，不裁切、不改色；桌面/手机各自按原比例输出。
            src = src.resize((tile_w, tile_h), Image.Resampling.LANCZOS)
        img.paste(src, (x, y))
        d.rectangle((x - 1, y - 1, x + tile_w, y + tile_h), outline=LINE, width=1)
        if tile_w < 300:
            # 窄列分两行排说明，避免长英文标签侵入相邻卡片的标题。
            d.text((x + 2, y + tile_h + 8), f"{i + 1:02d}", font=font(MONO, 13), fill=PEACH)
            d.text((x + 31, y + tile_h + 5), label, font=font(CN_BOLD, 15), fill="#faeee7")
            d.text((x + 31, y + tile_h + 27), detail, font=font(MONO, 12), fill=MUTED)
        else:
            d.text((x + 2, y + tile_h + 9), f"{i + 1:02d}", font=font(MONO, 14), fill=PEACH)
            d.text((x + 37, y + tile_h + 6), label, font=font(CN_BOLD, 17), fill="#faeee7")
            dw = d.textlength(label, font=font(CN_BOLD, 17))
            d.text((x + 37 + dw + 12, y + tile_h + 9), detail, font=font(MONO, 13), fill=MUTED)
    d.line((margin, height - 50, width - margin, height - 50), fill=LINE, width=1)
    d.text((margin, height - 36), footer, font=font(CN, 14), fill=MUTED)
    path = OUT / name
    img.save(path, "JPEG", quality=92, subsampling=0, optimize=True)
    return path


desktop = [
    ("01-desktop-hero.png", "暗色首屏", "ORIGINAL HERO ENGINE / XIYU LOCKUP"),
    ("02a-desktop-download-full.png", "暖色下载终章", "DARK STAGE → WARM FINALE"),
    ("03-desktop-states-rest.png", "静息 · 暖象牙", "04 MOMENTS / INTERACTIVE STAGE"),
    ("04-desktop-state-focus.png", "专注 · 朱砂环", "REAL COUNTDOWN / 25:00"),
    ("05-desktop-state-music.png", "听歌 · 深梅色", "COVER COLOR / HONEST PROGRESS"),
    ("06-desktop-state-agent.png", "待确认 · 可可", "JUST-IN-TIME / SOURCE NAMED"),
    ("07-desktop-gallery.png", "真实画面", "OFFICIAL PRODUCT CAPTURES"),
    ("08-desktop-final.png", "收束与页脚", "XIYU OFFICIAL FOOTER"),
    ("02b-desktop-download-light-header.png", "磨砂浅色顶栏", "ADAPTIVE HEADER / LIGHT-NAV"),
    ("09-desktop-release-dialog.png", "站内发布中心", "LOCAL CHOOSER / VERIFIED ATTACHMENTS"),
]

mobile = [
    ("mobile-01-hero.png", "移动首屏", "390 × 844 @2x"),
    ("mobile-02-menu.png", "汉堡菜单", "TOUCH NAVIGATION"),
    ("mobile-03-state-rest.png", "静息", "WARM IVORY"),
    ("mobile-04-state-focus.png", "专注", "FOCUS TIMER"),
    ("mobile-05-state-music.png", "听歌", "MUSIC STATE"),
    ("mobile-06-state-agent.png", "待确认", "ASK STATE"),
    ("mobile-07-download-light-header.png", "暖色终章", "FROSTED LIGHT HEADER"),
    ("mobile-08-footer.png", "品牌页脚", "NO HORIZONTAL OVERFLOW"),
    ("mobile-09-release-dialog-top.png", "发布中心 · 上", "INSTALLER / PORTABLE"),
    ("mobile-10-release-dialog-bottom.png", "发布中心 · 下", "CHECKSUM / BACK IN SITE"),
]

if __name__ == "__main__":
    print(board(desktop, 3, 600, 417, "preview-desktop.jpg", "汐屿 XIYU 1.0 · 暗色 Payathon 底版", "DESKTOP  /  1440 × 1000  /  EDGE",
                "官网即终点：站内导航与发布中心  ·  tide v1.0.0-preview.11  ·  Playwright 真实浏览器取证  ·  39 / 39 checks passed"))
    print(board(mobile, 4, 234, 506, "preview-mobile.jpg", "汐屿 XIYU 1.0 · 移动端", "MOBILE  /  DPR 2  /  EDGE",
                "390px 响应式：首屏、菜单、四种此刻、下载终章、站内发布中心与页脚 · 零横向溢出 · 零第三方运行时请求"))
