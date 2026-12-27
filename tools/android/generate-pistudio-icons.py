#!/usr/bin/env python3
"""Generate PiStudio launcher PNGs using only Python's standard library."""
import math, os, struct, sys, zlib

OUT = sys.argv[1] if len(sys.argv) > 1 else "target/android/pistudio-icons"
os.makedirs(OUT, exist_ok=True)

def inside_round_rect(x, y, size, radius):
    cx = min(max(x, radius), size-radius)
    cy = min(max(y, radius), size-radius)
    return (x-cx)*(x-cx) + (y-cy)*(y-cy) <= radius*radius

def inside_poly(x, y, pts):
    hit = False
    j = len(pts)-1
    for i, (xi, yi) in enumerate(pts):
        xj, yj = pts[j]
        if ((yi > y) != (yj > y)) and x < (xj-xi)*(y-yi)/(yj-yi) + xi:
            hit = not hit
        j = i
    return hit

def render(size):
    scale = 4
    n = size * scale
    pixels = bytearray(n*n*4)
    outer = [(0.25,0.20),(0.60,0.20),(0.75,0.27),(0.80,0.39),(0.77,0.48),(0.69,0.55),(0.43,0.55),(0.43,0.81),(0.25,0.81)]
    hole = [(0.43,0.32),(0.59,0.32),(0.65,0.36),(0.65,0.41),(0.59,0.45),(0.43,0.45)]
    outer = [(x*n,y*n) for x,y in outer]
    hole = [(x*n,y*n) for x,y in hole]
    dotx, doty, dotr = n*.77, n*.22, n*.045
    radius = n*.20
    for y in range(n):
        for x in range(n):
            if inside_round_rect(x+.5,y+.5,n,radius):
                t = (x+y)/(2*n)
                c = (32-int(16*t), 43-int(18*t), 82-int(34*t), 255)
                if inside_poly(x+.5,y+.5,outer):
                    c = (74, 190, 255, 255)
                    if inside_poly(x+.5,y+.5,hole):
                        c = (20, 27, 52, 255)
                if (x-dotx)**2 + (y-doty)**2 < dotr**2:
                    c = (255, 180, 84, 255)
                i=(y*n+x)*4
                pixels[i:i+4]=bytes(c)
    # 4x supersampling downsample by averaging each 4x4 block.
    small=bytearray(size*size*4)
    for y in range(size):
        for x in range(size):
            sums=[0,0,0,0]
            for sy in range(scale):
                for sx in range(scale):
                    i=(((y*scale+sy)*n)+(x*scale+sx))*4
                    for k in range(4): sums[k]+=pixels[i+k]
            j=(y*size+x)*4
            for k in range(4): small[j+k]=(sums[k]+8)//16
    raw=b"".join(b"\x00"+small[y*size*4:(y+1)*size*4] for y in range(size))
    def chunk(kind,data):
        return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data)&0xffffffff)
    png=b"\x89PNG\r\n\x1a\n"
    png+=chunk(b"IHDR",struct.pack(">2I5B",size,size,8,6,0,0,0))
    png+=chunk(b"IDAT",zlib.compress(raw,9))+chunk(b"IEND",b"")
    return png

for s in (48,64,128,256,512):
    with open(os.path.join(OUT,f"pistudio-{s}.png"),"wb") as f:
        f.write(render(s))
print(f"Generated PiStudio icons in {OUT}")
