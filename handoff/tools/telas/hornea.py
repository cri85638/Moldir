"""Hornea las telas escaneadas de Poly Haven (CC0) en crates/sculta-anime/data/cloth.bin.

    python3 -I hornea.py CARPETA_CON_ESCANEOS salida.bin [hoja.png]

De cada tela toma el mapa de normales, lo integra a alturas en milimetros (Poisson, por Fourier), quita las
ondas mas largas que la trama, recorta un trozo que se repite sin costura y lo comprime: DCT de 8x8 y un
codificador aritmetico binario que se adapta. Al lado va la luz propia del hilo (lo claro u oscuro que es
respecto a sus vecinos), a la mitad de resolucion. `weave.rs` lo lee.
"""
import concurrent.futures as cf, struct, sys
import numpy as np
from PIL import Image
Image.MAX_IMAGE_PIXELS = None

# nombre en el motor, escaneo, mm del escaneo, mm del trozo, onda mas larga que se queda (mm), escala, bytes de altura
TELAS = [
    ("cotton", "stretch_poplin", 270, 67, 8, 1.0, 46), ("linen", "rough_linen", 270, 135, 20, 1.0, 60),
    ("denim", "denim_fabric_04", 270, 100, 12, 1.0, 60), ("twill", "terlenka", 270, 67, 8, 1.0, 46),
    ("wool", "caban", 270, 135, 16, 1.0, 44), ("knit", "knitted_fleece", 270, 68, 14, 1.45, 60),
    ("corduroy", "ribbed_corduroy", 270, 100, 14, 1.25, 56), ("fleece", "polar_fleece", 270, 135, 22, 1.0, 34),
    ("silk", "crepe_georgette", 270, 67, 8, 1.0, 40), ("satin", "crepe_satin", 270, 67, 8, 1.0, 44),
    ("velvet", "velour_velvet", 270, 135, 26, 1.0, 34), ("leather", "leather_red_02", 600, 150, 26, 0.8, 60),
    ("jersey", "cotton_jersey", 270, 67, 8, 1.0, 50), ("sweat", "jogging_melange", 270, 80, 14, 1.0, 52),
    ("tweed", "poly_wool_herringbone", 270, 100, 14, 1.0, 60), ("suede", "scuba_suede", 270, 100, 14, 1.0, 44),
    ("lycra", "bi_stretch", 270, 67, 8, 1.0, 42),
]
N, T = 512, 256


def alturas(ruta, mm):
    im = np.asarray(Image.open(ruta).convert("RGB"), np.float64) / 255 * 2 - 1
    nz = np.maximum(im[..., 2], 0.2)
    p, q = -im[..., 0] / nz, im[..., 1] / nz          # dz/dx, dz/dy con las filas hacia abajo (verde = arriba)
    p -= p.mean(); q -= q.mean()
    h, w = p.shape
    fx, fy = np.fft.fftfreq(w, mm / w) * 2j * np.pi, np.fft.fftfreq(h, mm / h)[:, None] * 2j * np.pi
    k = (np.abs(fx) ** 2 + np.abs(fy) ** 2); k[0, 0] = 1
    z = (np.conj(fx) * np.fft.fft2(p) + np.conj(fy) * np.fft.fft2(q)) / k
    z[0, 0] = 0
    return z, np.sqrt(k) / (2 * np.pi)


def alto(z, k, onda):
    """Quita, sin escalon, las ondas mas largas que `onda` milimetros."""
    return np.real(np.fft.ifft2(z * (1 - np.exp(-0.5 * (k * onda) ** 2 / 0.25))))


def trozo(capas, lado, cruce):
    """Un cuadrado de `lado` pixeles que se repite: donde mejor casan sus dos orillas, fundidas en `cruce`."""
    z = capas[0]
    for eje in (1, 0):
        z = capas[0]; largo = z.shape[eje]
        pasos = np.arange(0, largo - int(lado * 1.06) - cruce - 1, max(1, lado // 16))
        mejor = (1e9, 0, lado)
        filas = np.moveaxis(z, eje, 0)[:, ::7]
        for l in range(int(lado * 0.95), int(lado * 1.05)):
            for a in pasos[:10]:
                d = float(np.mean((filas[a:a + cruce] - filas[a + l:a + l + cruce]) ** 2))
                if d < mejor[0]: mejor = (d, a, l)
        _, a, l = mejor
        w = 0.5 - 0.5 * np.cos(np.pi * (np.arange(cruce) + 0.5) / cruce)
        fuera = []
        for c in capas:
            c = np.moveaxis(c, eje, 0)
            t = c[a:a + l].copy(); f = w.reshape(-1, *([1] * (c.ndim - 1)))
            u, v = c[a:a + cruce], c[a + l:a + l + cruce]
            # Dos tramas que no casan se borrarian al fundirse: se les devuelve la fuerza que pierden.
            r = float(np.clip(np.mean(u * v) / max(1e-12, np.sqrt(np.mean(u * u) * np.mean(v * v))), 0, 1))
            t[:cruce] = (u * f + v * (1 - f)) / np.sqrt(f * f + (1 - f) ** 2 + 2 * r * f * (1 - f))
            fuera.append(np.moveaxis(t, 0, eje))
        capas = fuera
    return capas


def escala(z, n):
    """Al tamano n x n, por Fourier: sigue siendo periodico."""
    h, w = z.shape; f = np.fft.fftshift(np.fft.fft2(z)); g = np.zeros((n, n), complex)
    a, b = min(n, h) // 2, min(n, w) // 2
    g[n // 2 - a:n // 2 + a, n // 2 - b:n // 2 + b] = f[h // 2 - a:h // 2 + a, w // 2 - b:w // 2 + b]
    r = np.hypot(*np.meshgrid(np.arange(n) - n // 2, np.arange(n) - n // 2)) / (n / 2)
    g *= np.clip((1.12 - r) / 0.24, 0, 1)
    return np.real(np.fft.ifft2(np.fft.ifftshift(g))) * n * n / (h * w)


D = np.array([[np.sqrt((1 if i == 0 else 2) / 8) * np.cos((2 * j + 1) * i * np.pi / 16) for j in range(8)] for i in range(8)])
ZIG = sorted(range(64), key=lambda i: (i // 8 + i % 8, (i // 8 if (i // 8 + i % 8) % 2 else i % 8)))
PESO = np.array([1 + 0.16 * (i // 8 + i % 8) for i in ZIG])


class Lapiz:
    """El codificador de LZMA: un bit cada vez, con probabilidades que aprenden."""
    def __init__(s): s.low, s.r, s.cache, s.n, s.out, s.p = 0, 0xFFFFFFFF, 0, 1, bytearray(), {}
    def corre(s):
        if s.low < 0xFF000000 or s.low > 0xFFFFFFFF:
            c = s.low >> 32
            s.out.append((s.cache + c) & 255)
            s.out.extend(bytes([(255 + c) & 255]) * (s.n - 1))
            s.cache, s.n = (s.low >> 24) & 255, 0
        s.n += 1; s.low = (s.low & 0x00FFFFFF) << 8
    def bit(s, k, b):
        p = s.p.get(k, 1024); m = (s.r >> 11) * p
        if b: s.low += m; s.r -= m; s.p[k] = p - (p >> 5)
        else: s.r = m; s.p[k] = p + ((2048 - p) >> 5)
        while s.r < 1 << 24: s.r = (s.r << 8) & 0xFFFFFFFF; s.corre()
    def crudo(s, b):
        s.r >>= 1
        if b: s.low += s.r
        while s.r < 1 << 24: s.r = (s.r << 8) & 0xFFFFFFFF; s.corre()
    def fin(s):
        for _ in range(5): s.corre()
        return bytes(s.out)


def guarda(z, paso):
    """La imagen comprimida con pasos de `paso`, y como queda."""
    n = z.shape[0]; m = n // 8
    b = z.reshape(m, 8, m, 8).transpose(0, 2, 1, 3)
    c = np.einsum("ij,abjk,lk->abil", D, b, D).reshape(m, m, 64)[..., ZIG]
    q = c / (paso * PESO); q = (np.sign(q) * np.floor(np.abs(q) + 0.40)).astype(int)
    back = np.zeros((m, m, 64)); back[..., ZIG] = q * paso * PESO
    v = np.einsum("ji,abjk,kl->abil", D, back.reshape(m, m, 8, 8), D).transpose(0, 2, 1, 3).reshape(n, n)
    l = Lapiz(); ql = q.tolist(); cero = [0] * 64
    for y in range(m):
        for x in range(m):
            t = ql[y][x]; iz = ql[y][x - 1] if x else cero; ar = ql[y - 1][x] if y else cero
            ult = max((i for i in range(64) if t[i]), default=-1)
            g = (ult + 4) // 4                       # 0 nada, 1..16 grupos de cuatro
            k = 1
            for i in (4, 3, 2, 1, 0): e = g >> i & 1; l.bit((0, k), e); k = 2 * k + e
            for i in range(4 * g):
                a = abs(t[i]); cerca = min(2, abs(iz[i]) + abs(ar[i]))
                l.bit((1, i, cerca), a > 0)
                if a:
                    banda = min(7, i // 6)
                    for j in range(1, 15):
                        l.bit((2, banda, j), a > j)
                        if a == j: break
                    else:
                        e = a - 15; nb = (e + 1).bit_length()
                        for _ in range(nb - 1): l.crudo(1)
                        l.crudo(0)
                        for i2 in range(nb - 2, -1, -1): l.crudo((e + 1) >> i2 & 1)
                    l.crudo(t[i] < 0)
    return l.fin(), v


def una(a):
    (nombre, foto, mm, lado, onda, crece, kb), raiz = a
    z, k = alturas(f"{raiz}/{foto}/nor_gl.png", mm); z = alto(z, k, onda)
    try:
        d = np.asarray(Image.open(f"{raiz}/{foto}/Diffuse.jpg").convert("RGB").resize(z.shape[::-1], Image.LANCZOS), np.float64) / 255
        d = np.where(d > 0.04045, ((d + 0.055) / 1.055) ** 2.4, d / 12.92) @ [0.2126, 0.7152, 0.0722]
        luz = np.log(np.maximum(d, 0.004)); luz = alto(np.fft.fft2(luz - luz.mean()), k, onda * 1.6)
        luz = np.clip(luz, -0.9, 0.7)
    except FileNotFoundError:
        luz = np.zeros_like(z)
    px = z.shape[0] / mm; l = int(lado * px)
    if l >= z.shape[0] - 8: capas = [z, luz]
    else: capas = trozo([z, luz], l, int(min(9 * px, l * 0.14)))
    z, luz = escala(capas[0], N), escala(capas[1], T)
    z = np.clip(z, -5 * z.std(), 5 * z.std())
    lo, hi = 0.02, 2.0                                # el paso que da el peso pedido
    for _ in range(6):
        p = (lo * hi) ** 0.5
        n = np.count_nonzero(np.abs(np.einsum("ij,abjk,lk->abil", D, z.reshape(64, 8, 64, 8).transpose(0, 2, 1, 3), D).reshape(64, 64, 64)[..., ZIG] / (p * z.std() * PESO)) > 0.6)
        if n * 0.72 > kb * 1000: lo = p
        else: hi = p
    a, va = guarda(z, p * z.std()); b, vb = guarda(luz, max(0.05, 0.42 * luz.std()))
    ruido = np.std(va - z) / z.std()
    print(f"{nombre:9} altura {z.std():.3f} mm, luz {luz.std():.3f}, {len(a)/1000:.0f}+{len(b)/1000:.0f} kB, error {100*ruido:.0f} %", flush=True)
    cab = struct.pack("<10sfffII", nombre.encode(), lado * crece, p * z.std(), max(0.05, 0.42 * luz.std()), len(a), len(b))
    return cab, a + b, va, vb


if __name__ == "__main__":
    with cf.ProcessPoolExecutor(3) as ex: r = list(ex.map(una, [(t, sys.argv[1]) for t in TELAS]))
    with open(sys.argv[2], "wb") as f:
        f.write(struct.pack("<4sI", b"CLTH", len(r)))
        for c, _, _, _ in r: f.write(c)
        for _, d, _, _ in r: f.write(d)
    print("total", sum(len(d) for _, d, _, _ in r) // 1000, "kB")
    if len(sys.argv) > 3:
        S = 300; hoja = Image.new("RGB", (6 * S, 3 * S))
        for i, (_, _, z, l) in enumerate(r):
            z = np.tile(z, (2, 2))[362:662, 362:662]; l = np.repeat(np.repeat(np.tile(l, (2, 2)), 2, 0), 2, 1)[362:662, 362:662]
            gy, gx = np.gradient(z / (4 * z.std())); s = np.clip(0.62 - 0.9 * gx - 1.1 * gy, 0, 1) * np.exp(l)
            hoja.paste(Image.fromarray((np.clip(s, 0, 1) * 255).astype(np.uint8)).convert("RGB"), (i % 6 * S, i // 6 * S))
        hoja.save(sys.argv[3])
