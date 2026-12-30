# 설치 프로그램에 들어가는 그림을 로고에서 만듭니다.
# 실행: python3 installer/art.py [영문 글꼴] [한글 글꼴]  → installer/art/ 아래에 씀
# 지금 그림은 Geist와 Paperlogy(둘 다 OFL)의 굵은 글씨로 만들었습니다.
# 필요한 것: Pillow. 글꼴을 주지 않으면 글자 없이 로고만 그립니다.
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "art"
LOGO = Image.open(HERE.parent / "StellaDesk_Logo.png").convert("RGBA")

# 옆 그림은 164:314, 100% 배율에서 202x386
SIDE = (202, 386)
SMALL = 58
SCALES = (1, 1.5, 2)
# 크게 그린 뒤 줄여서 가장자리를 부드럽게 함
OVER = 4

BACK = (33, 29, 31)
STAR = (217, 169, 240)


def star():
    # 로고 가운데의 네 갈래 별만 떼어 냄. 테두리는 푸른빛, 별은 분홍빛
    r, g, _, a = LOGO.split()
    px = [av if rv - gv > 20 else 0 for rv, gv, av in zip(r.tobytes(), g.tobytes(), a.tobytes())]
    mask = Image.new("L", LOGO.size)
    mask.putdata(px)
    return mask.crop(mask.getbbox())


def side(font, name):
    w, h = SIDE[0] * OVER, SIDE[1] * OVER
    img = Image.new("RGBA", (w, h), BACK + (255,))

    # 오른쪽 아래에 크게 걸치는 별. 왼쪽 아래로 갈수록 바탕에 스며듦
    n = round(w * 1.05)
    shape = star().resize((n, n), Image.LANCZOS)
    fade = Image.new("L", (64, 64))
    fade.putdata([round(18 + 215 * ((x + 63 - y) / 126) ** 1.4) for y in range(64) for x in range(64)])
    fade = fade.resize((n, n), Image.BICUBIC)
    big = Image.new("RGBA", (n, n), STAR + (0,))
    big.putalpha(Image.composite(fade, Image.new("L", (n, n)), shape))
    img.alpha_composite(big, (round(w * 0.36), round(h * 0.67)))

    # 가운데 로고와 이름
    size = round(w * 0.42)
    at = ((w - size) // 2, round(h * 0.3))
    img.alpha_composite(LOGO.resize((size, size), Image.LANCZOS), at)
    if font:
        f = ImageFont.truetype(font, 24 * OVER)
        try:
            f.set_variation_by_name("Bold")
        except Exception:
            pass
        ImageDraw.Draw(img).text((w / 2, at[1] + size + 24 * OVER), name, font=f, fill=STAR + (255,), anchor="mm")
    return img.convert("RGB")


def small():
    # 여백을 조금 둔 로고, 바탕은 비침
    n = SMALL * OVER * 2
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    size = round(n * 0.86)
    img.alpha_composite(LOGO.resize((size, size), Image.LANCZOS), ((n - size) // 2, (n - size) // 2))
    return img


def main():
    font = sys.argv[1] if len(sys.argv) > 1 else None
    hangul = sys.argv[2] if len(sys.argv) > 2 else font
    OUT.mkdir(exist_ok=True)
    # 이름은 설치 언어를 따름. 한국어만 한글로 적음
    s, ko, m = side(font, "StellaDesk"), side(hangul, "스텔라데스크"), small()
    for k in SCALES:
        tag = round(k * 100)
        s.resize((round(SIDE[0] * k), round(SIDE[1] * k)), Image.LANCZOS).save(OUT / f"side-{tag}.bmp")
        ko.resize((round(SIDE[0] * k), round(SIDE[1] * k)), Image.LANCZOS).save(OUT / f"side-ko-{tag}.bmp")
        n = round(SMALL * k)
        one = m.resize((n, n), Image.LANCZOS)
        one.save(OUT / f"small-{tag}.png")
        # 비침을 모르는 옛 Inno Setup에서는 흰 바탕
        flat = Image.new("RGBA", (n, n), (255, 255, 255, 255))
        flat.alpha_composite(one)
        flat.convert("RGB").save(OUT / f"small-{tag}.bmp")


main()
