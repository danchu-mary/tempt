# 설치 프로그램에 들어가는 그림을 로고에서 만듭니다.
# 실행: python3 installer/art.py [영문 글꼴] [한글 글꼴] [미리 보기.png]  → installer/art/ 아래에 씀
# 지금 그림은 Geist와 Paperlogy(둘 다 OFL)의 굵은 글씨로 만들었습니다.
# 필요한 것: Pillow. 글꼴을 주지 않으면 글자 없이 로고만 그립니다.
#
# 설치 화면은 Inno Setup의 기본 화면을 쓰지 않고 이 그림들을 직접 놓아 만듭니다(stelladesk.iss의 [Code]).
# 그림은 모두 화면 바탕색 위에 그려서, 비침을 모르는 옛 Inno Setup에서도 같게 보입니다.
# 크기는 100% 배율의 두 배로 만들고 설치 프로그램이 줄여서 씁니다.
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "art"
LOGO = Image.open(HERE.parent / "StellaDesk_Logo.png").convert("RGBA")

# 만드는 배율과, 가장자리를 부드럽게 하려고 더 크게 그리는 배율
K = 2
OVER = 3

BACK = (33, 29, 31)
STAR = (217, 169, 240)
TRACK = (62, 56, 60)

# 100% 배율에서의 크기. stelladesk.iss의 숫자와 같아야 함
MARK = (300, 170)
STAR_SIZE = 280
BUTTON = (220, 46)
ICON = 58


def canvas(w, h):
    return Image.new("RGBA", (w * K * OVER, h * K * OVER), BACK + (255,))


def done(img, name):
    w, h = img.size
    img.convert("RGB").resize((w // OVER, h // OVER), Image.LANCZOS).save(OUT / name)


def star():
    # 로고 가운데의 네 갈래 별만 떼어 냄. 테두리는 푸른빛, 별은 분홍빛
    r, g, _, a = LOGO.split()
    px = [av if rv - gv > 20 else 0 for rv, gv, av in zip(r.tobytes(), g.tobytes(), a.tobytes())]
    mask = Image.new("L", LOGO.size)
    mask.putdata(px)
    return mask.crop(mask.getbbox())


def big_star():
    # 오른쪽 아래에 걸치는 큰 별. 왼쪽 아래로 갈수록 바탕에 스며듦
    img = canvas(STAR_SIZE, STAR_SIZE)
    n = img.width
    shape = star().resize((n, n), Image.LANCZOS)
    fade = Image.new("L", (64, 64))
    fade.putdata([round(14 + 205 * ((x + 63 - y) / 126) ** 1.5) for y in range(64) for x in range(64)])
    fade = fade.resize((n, n), Image.BICUBIC)
    layer = Image.new("RGBA", (n, n), STAR + (0,))
    layer.putalpha(Image.composite(fade, Image.new("L", (n, n)), shape))
    img.alpha_composite(layer)
    return img


def mark(font, name):
    # 로고와 그 아래 이름
    img = canvas(*MARK)
    w, _ = img.size
    u = K * OVER
    size = 104 * u
    img.alpha_composite(LOGO.resize((size, size), Image.LANCZOS), ((w - size) // 2, 4 * u))
    if font:
        f = ImageFont.truetype(font, 34 * u)
        try:
            f.set_variation_by_name("Bold")
        except Exception:
            pass
        ImageDraw.Draw(img).text((w / 2, 142 * u), name, font=f, fill=STAR + (255,), anchor="mm")
    return img


def button():
    # 글자는 설치 프로그램이 언어에 맞춰 위에 적음
    img = canvas(*BUTTON)
    w, h = img.size
    ImageDraw.Draw(img).rounded_rectangle((0, 0, w - 1, h - 1), radius=h // 2, fill=STAR + (255,))
    return img


def flat(colour, name):
    Image.new("RGB", (8, 8), colour).save(OUT / name)


def preview(path, font):
    # 설치 스크립트와 같은 자리에 놓아 본 모습. 글자는 설치 프로그램이 시스템 글꼴로 적으므로 대강의 모습
    W, H = 600, 420
    img = Image.new("RGB", (W * K, H * K), BACK)

    def paste(name, x, y):
        img.paste(Image.open(OUT / name), (round(x * K), round(y * K)))

    paste("star.bmp", W - STAR_SIZE * 0.64, H - STAR_SIZE * 0.6)
    paste("mark-ko.bmp", (W - MARK[0]) / 2, 40)
    paste("button.bmp", (W - BUTTON[0]) / 2, H - 126)
    if font:
        d = ImageDraw.Draw(img)

        def words(t, y, size, colour):
            d.text((W * K / 2, y * K), t, font=ImageFont.truetype(font, size * K), fill=colour, anchor="mm")

        words("좋아하는 스텔라의 색으로 꾸미는 Windows 11 작업 표시줄", 232, 13, (185, 180, 186))
        words("설치", H - 103, 15, (33, 29, 31))
        words("현재 사용자에게만 설치하며 관리자 권한이 필요하지 않습니다.", H - 60, 11, (126, 122, 128))
        words("팬이 만든 비공식 프로그램이며, 스텔라이브 및 소속 스텔라와 무관합니다.", H - 20, 10, (126, 122, 128))
    img.save(path)


def main():
    font = sys.argv[1] if len(sys.argv) > 1 else None
    hangul = sys.argv[2] if len(sys.argv) > 2 else font
    OUT.mkdir(exist_ok=True)
    for old in OUT.glob("*"):
        old.unlink()
    done(big_star(), "star.bmp")
    # 이름은 설치 언어를 따름. 한국어만 한글로 적음
    done(mark(font, "StellaDesk"), "mark.bmp")
    done(mark(hangul, "스텔라데스크"), "mark-ko.bmp")
    done(button(), "button.bmp")
    flat(BACK, "back.bmp")
    flat(TRACK, "track.bmp")
    flat(STAR, "fill.bmp")
    # 제목 표시줄 옆에 쓰이는 작은 로고
    n = ICON * K
    small = Image.new("RGBA", (n, n), BACK + (255,))
    size = round(n * 0.86)
    small.alpha_composite(LOGO.resize((size, size), Image.LANCZOS), ((n - size) // 2, (n - size) // 2))
    small.convert("RGB").save(OUT / "small.bmp")
    if len(sys.argv) > 3:
        preview(sys.argv[3], hangul)


main()
