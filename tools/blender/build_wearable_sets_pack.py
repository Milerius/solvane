"""Solvane | Sun-Ink Couture. Run Blender 5.3.1 -b --factory-startup -P this_file.

Optional arguments after -- are --mesh, --render (reuse GLB), --icons, --plate
and --draft. Use --verify alone to check the published assets and rig motion.
Local millimetres, +X character left, -Y towards the viewer.
Each Cycles sitting starts from the exported rigid meshes, including their UVs.
"""
import json
import struct
import sys
import zlib
from math import cos, sin, tau, pi, radians
from pathlib import Path

import bpy
import numpy as np
import OpenImageIO as oiio
from mathutils import Matrix, Vector as V

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tooling")]
import check_coplanar
import build_dawnbreak_cast as loom
from build_dawnbreak_cast import (local, body, grid, lathe, tube, ring, gem, orb,
                                  feather, link, kit, BATCH, O, SIGNS)

OUT = ROOT / "assets/runtime"
PACK = OUT / "equipment_sets_pack.glb"
META = OUT / "equipment_sets_meta.json"
ICONS = OUT / "textures/item_icons_atlas.png"
PLATE = OUT / "textures/equipment_sets_preview.png"
SETS = ("dawnbreak_initiate", "sun_dew_artisan", "valdoria_vanguard", "bell_archon_relic")
SLOTS = ("Helm", "Weapon", "Offhand", "Cloak")
SOCKETS = ("Socket_Head", "Socket_Hand_R", "Socket_Hand_L", "Socket_Back", "Prop")
# Slot-major, then visual byte. Atlas cells follow the one-based recipe code.
CATALOG = (
    ("helm_sun_crest", 10, 0), ("helm_astral_crown", 7, 1), ("helm_ranger_hood", 3, 2),
    ("weapon_bell_hammer", 8, 2), ("weapon_astral_staff", 4, 3), ("weapon_crescent_blades", 9, 0),
    ("offhand_aegis_tower", 5, 3), ("offhand_sun_buckler", 14, 2), ("offhand_spirit_orb", 15, 1),
    ("cloak_warden_cape", 2, 0), ("cloak_guild_mantle", 12, 1), ("cloak_rune_pack", 13, 3),
    ("tonic_sundew", 1, None), ("tonic_saltleaf", 16, None),
    ("key_silent_crypt", 6, None), ("key_bell_belfry", 11, None),
)
GOLD, GLINT, BRASS, COPPER, BRONZE = "mf6ae3b", "mffea94", "mc67627", "m8f401c", "m502331"
IRON, STEEL, SILVER, PEARL = "s161a34", "s445475", "sb8d8ed", "sf2ffff"
INK, NAVY, INDIGO, BLUE = "101329", "1c2150", "323a87", "5562bf"
CREAM, CHALK, SAND, CLAY = "ffe1ac", "fff9dd", "e4ad70", "a35732"
CLARET, RED, CORAL, SUN = "681332", "ca2037", "ff5034", "ff9745"
PINE, TEAL, JADE, MINT = "062c41", "006574", "0bb7a1", "70f6cd"
DEEP, SEA, AQUA, ICE = "j095079", "j0bd8db", "a50fff9", "acfffff"
HONEY, FLAME, LIGHT, RUBY = "jff8416", "fffbc23", "fffff93", "jff3221"
FACET = (ICE, AQUA, DEEP, SEA)
SOLAR = (LIGHT, HONEY, RUBY, FLAME)
METAL = (BRASS, GLINT, GOLD, COPPER)
FROST = (SILVER, PEARL, STEEL, SILVER)
PALETTE = (GOLD, GLINT, BRASS, COPPER, BRONZE, IRON, STEEL, SILVER, PEARL,
           INK, NAVY, INDIGO, BLUE, CREAM, CHALK, SAND, CLAY, CLARET, RED, CORAL,
           SUN, PINE, TEAL, JADE, MINT, DEEP, SEA, AQUA, ICE, HONEY, FLAME, LIGHT, RUBY)
FACE = (90, 0, 0)


def record(i):
    item, code, group = CATALOG[i]
    socket = SOCKETS[min(i//3, 4)]
    rig_name = socket.replace("Hand_", "Hand") if i < 12 else None
    node = f"Equip_{SLOTS[i//3]}_{i%3+1}" if i < 12 else item
    col, row = (code-1)%4, (code-1)//4
    return dict(node=node, socket=socket, rig_socket=rig_name, recipe=code,
                suppress_hair=i == 2, coverage_mask=3 if i == 2 else 0,
                set_id=SETS[group] if group is not None else None,
                atlas_cell=[col, row], uv_rect=[col/4, row/4, (col+1)/4, (row+1)/4])


def radial(n, r, z=0, offset=0):
    for i in range(n):
        a = 360*i/n+offset
        yield (r*sin(radians(a)), -r*cos(radians(a)), z), a


def studs(p, radius, count, size, color, start=0):
    with local(p, FACE):
        for pos, angle in radial(count, radius, offset=start):
            gem(pos, size, size*.67, size, color, (0, 0, angle))


def seal(p, r, center=FACET, frame=METAL, aspect=1.5):
    with local(p):
        gem(O, r, r*aspect, r*.52, frame)
        gem((0, -r*.46, 0), r*.69, r*aspect*.72, r*.5, center)


def disc(p, r, d, colors, n=16, smooth=.58):
    with local(p, FACE):
        lathe([(-d*.5,r*.86), (0,r), (.55*d,r*.94), (d,.73*r)], colors, n, smooth)


def quill(rows, colors):
    """Split a curved metal leaf into bright bevels and a shadowed spine."""
    a, b, c, d = colors
    feather(rows, (a, b, d, d, b, c))


def ray(p, angle, length, width, colors, bend=0, relief=8):
    with local(p, (0, angle, 0)):
        quill([(0,0,0,width*.31,relief*.6), (0,-2,length*.32,width,relief),
               (bend*.32,0,length*.7,width*.6,relief*.7),
               (bend,2,length,1,1)], colors)


def ribbon(path, width, depth, colors):
    grid([[(x+dx*width,y+dy*depth,z) for dx,dy in
           [(-1,0),(-.83,-1),(.83,-1),(1,0),(.86,1),(-.86,1)]] for x,y,z in path],
         lambda k,i: colors[i%3], .71)


def braid(radius, z1, z2, turns, gauge, color, n, phase=0):
    t = np.linspace(0, 1, n)
    tube([(radius*sin(tau*turns*x+phase), -radius*cos(tau*turns*x+phase),
           z1+x*(z2-z1)) for x in t], gauge, color, 5)


def brow(w, d, z, tilt, colors, end):
    rows = []
    for a in np.linspace(-end, end, 23):
        t = radians(a)
        h = z + tilt*sin(t)**2 - 12*cos(t)
        rows.append([((w+dr)*sin(t), -(d+dr)*cos(t), h+dz) for dr,dz in
                     [(-5,-10),(3,-14),(9,-10),(9,9),(4,14),(-5,10)]])
    grid(rows, lambda k,i: colors[i%len(colors)], .78)
    for s in SIGNS:
        for a in [47, 86, end]:
            t = radians(a)
            with local((s*w*sin(t),-d*cos(t),z+tilt*sin(t)**2-12*cos(t)), (0,0,s*a)):
                seal((0,-10,0), 11 if a<100 else 18, colors[-1], colors[1])


def sunrise():
    brow(130,152,22,-22,(COPPER,GOLD,RED,GLINT,GOLD,BRASS),122)
    with local((0,-169,20)):
        disc((0,6,-3),33,13,BRASS,12)
        for s in SIGNS:
            tube([(0,-5,9),(s*46,7,27),(s*91,27,42),(s*124,62,29),
                  (s*119,99,10)],9,GOLD,6)
            tube([(s*20,-1,35),(s*53,8,66),(s*75,17,60)],6,BRASS,5)
        for i in range(-4,5):
            a = i*19
            size = 147-abs(i)*12 if i%2==0 else 106-abs(i)*9
            ray((24*sin(radians(a)),abs(i)**2*2,24*cos(radians(a))),
                a,size,19 if i%2==0 else 13,(GOLD,GLINT,BRASS,COPPER))
            if i%2==0:
                with local(angles=(0,a,0)):
                    gem((0,abs(i)**2*2-8,80),8,32,5,(CORAL,SUN,RED,CLARET))
        for s in SIGNS:
            for j in range(3):
                ray((s*(47+24*j),19+21*j,0),s*(64-17*j),87-j*8,14,
                    (CREAM,GLINT,GOLD,BRASS),s*11)
        disc((0,-9,0),53,18,[COPPER,GOLD,GLINT])
        disc((0,-24,0),40,12,[RED,CORAL,SUN])
        ring((0,-37,0),29,4,GOLD,FACE,18)
        seal((0,-40,0),22,SOLAR,METAL,1.1)
        studs((0,-22,0),45,12,4,GLINT)


def diadem():
    brow(137,157,23,-14,(STEEL,SILVER,TEAL,PEARL,SILVER,JADE),131)
    with local((0,-175,5)):
        disc((0,-1,9),16,21,SILVER,10)
        for s in SIGNS:
            tube([(s*x,y,z) for x,y,z in [(0,-9,10),(49,-4,20),(112,18,14),
                  (146,52,55),(152,72,81)]],5,SILVER,5)
            tube([(s*112,17,14),(s*100,58,8)],6,STEEL,6)
            for j in range(2):
                tube([(s*x,y+j*6,z+j*20) for x,y,z in
                      [(7,-5,7),(48,-3,27),(85,13,31),(124,37,48),(157,79,98)]],
                     [6,5,4,5,1.1], SILVER if not j else JADE, 6)
            tube([(s*x,y,z) for x,y,z in
                  [(17,-4,5),(54,-7,51),(57,-3,98),(32,4,135),(23,5,153)]],
                 [11,8,7,5,1],PEARL,6)
            ray((s*80,14,30),s*31,99,13,(JADE,PEARL,TEAL,STEEL),s*21)
            for x,y,z,r in [(111,18,14,13),(146,52,55,9),(57,-4,67,6),(36,1,118,5)]:
                orb((s*x,y,z),(r,r,r),PEARL,7)
            seal((s*113,15,-9),10,FACET,FROST,2)
        tube([(0,2,13),(0,4,48)],4,GLINT,5)
        ring((0,4,85),38,2.5,GLINT,FACE,20,sides=4)
        gem((0,-8,86),25,59,23,FACET)
        gem((0,-5,161),7,13,7,ICE)
        seal((0,-16,11),19,FACET,FROST,1.4)


def hood():
    # Open, double-layer cowl. Each row moves rearward from the face opening.
    rows = []
    for y,w,top,hem,fold in [(-171,136,51,-167,1), (-181,154,71,-184,2),
                             (-151,168,112,-207,4), (-103,173,140,-205,6),
                             (-22,178,155,-210,8), (92,168,148,-197,7),
                             (180,145,116,-169,6), (221,96,59,-118,5),
                             (249,37,22,-64,2), (258,7,2,-14,0)]:
        row = []
        for j in range(24):
            a = j*tau/24
            c = cos(a)
            h = (top+hem)/2 + (top-hem)*.5*c
            r = 1+fold*.012*cos(7*a)
            x = w*sin(a)*r*(1-.15*c)
            row.append((x, y+max(0,-c)*max(0,-y)*.95, h+fold*cos(6*a)))
        rows.append(row)
    shell = rows + [[(.895*x,y-10,.86*z-5) for x,y,z in row] for row in rows[::-1]]
    def cloth(k,i):
        if k>=len(rows)-1:
            return INK if k<len(shell)-1 else CLARET
        if k<=1:
            return (GOLD, BRASS)[k]
        return INDIGO if i%4 in (0,3) else NAVY
    grid(shell,cloth,.55,circuit=True)
    for s in SIGNS:
        tube([(s*x,y,z) for x,y,z in [(8,-200,25),(72,-196,54),(127,-168,39),
              (153,-136,-28),(162,-102,-104),(132,-76,-190)]],[9,16,16,10,7,2],BRASS,7)
        for j in range(3):
            ray((s*(47+j*27),-196+j*9,37),s*(62-j*14),78,17-j*2,METAL)
        seal((s*150,-165,-81),18,SOLAR,METAL)
    seal((0,-206,52),36,SOLAR,METAL,1.3)
    for side in SIGNS:
        for i,col in [(3,GOLD),(4,BLUE),(9,BRASS)]:
            tube([row[side*i] for row in rows[1:8]],4 if i==3 else 3,col,5)
        for j in range(3):
            x,y,z = rows[3+j][side*5]
            with local((x+side*7,y,z),(0,0,side*90)):
                gem(O,12,24,9,METAL if j==1 else BRASS)
    for j in range(4):
        with local((j*10-8, -102+j*26, 129-j*2), (0,0,-69)):
            quill([(0,0,0,15,12),(-33,0,58,35,18),(-95,3,139,49,18),
                   (-188,6,151-j*25,39,11),(-281+j*14,8,99-j*29,21,8),
                   (-355+j*19,14,6-j*32,1,1)],(CORAL,RED,CLARET,RED))


def falchion():
    lathe([(-148,9),(-130,26),(-109,19),(-97,15),(93,16),(105,24),(132,23)],
          [GOLD,BRASS,GLINT,RED,BRASS,GOLD],10)
    braid(15,-95,94,7,3.8,CORAL,58)
    seal((0,-20,-123),15,SOLAR,METAL)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            quill([(14,0,98,13,15),(58,0,121,45,19),(105,0,157,27,12),
                   (134,0,206,2,2)], METAL)
            ray((24,-4,115),125,87,11,(RED,SUN,CORAL,CLARET),-19)
    quill([(0,0,123,31,16),(-42,0,202,50,21),(-80,0,291,68,24),
           (-94,0,387,76,25),(-76,0,491,60,21),(-36,0,578,42,16),
           (32,0,658,23,10),(120,0,719,1,1)],(GOLD,CHALK,CREAM,BRASS))
    quill([(0,0,135,22,13),(29,0,199,26,15),(66,0,244,27,12),
           (82,0,310,20,10),(73,0,378,13,7),(43,0,422,1,1)],(CREAM,GLINT,GOLD,COPPER))
    tube([(-11,-17,152),(-46,-22,218),(-81,-25,295),(-94,-26,387),
          (-76,-22,491),(-36,-17,578),(32,-11,658)],[6,9,10,9,6,4,1],BRASS,5)
    for x,z,w in [(-50,233,10),(-81,296,15),(-94,375,12),(-88,438,7)]:
        gem((x,-32,z),w,w*2.7,6,SOLAR,(0,-10,0))
    disc((0,-19,135),43,14,[BRONZE,BRASS,GOLD],12)
    seal((0,-36,135),30,SOLAR,METAL,1.24)
    ribbon([(-15,1,-98),(-52,8,-126),(-76,17,-167),(-136,15,-188),
            (-154,23,-218)],12,4,(GOLD,RED,SUN))


def hammer():
    lathe([(-243,13),(-226,32),(-192,31),(-179,21),(149,21),(161,32),
           (187,31),(200,23),(352,27),(391,48),(423,49)],
          [GLINT,BRASS,GOLD,NAVY,GOLD,BRASS,GOLD,RED,BRONZE,GOLD],10)
    braid(20,-174,147,8,4,RED,66)
    seal((0,-32,-210),17,SOLAR,METAL,1.2)
    for z in [205,254,303,351]:
        ring((0,0,z),26,5,BRASS,n=10,sides=5)
    # A flared octagonal bell and compact balancing poll share a forged yoke.
    with local((0,0,494),(0,-90,0)):
        levels = [(-211,94),(-198,112),(-170,112),(-157,96),(-129,84),(-112,104),
                  (-90,111),(54,111),(74,122),(134,147),(142,169),(171,170),
                  (187,152),(199,152),(203,126),(197,84)]
        colors = [STEEL,GOLD,BRASS,IRON,COPPER,GOLD,BRONZE,BRASS,
                  RED,GOLD,BRASS,GLINT,IRON,STEEL,BRONZE]
        lathe(levels,colors,8,0,phase=.5)
        for pos,a in radial(8,0):
            with local(angles=(0,0,a)):
                quill([(0,-103,-95,17,7),(0,-111,-51,9,9),(0,-111,44,13,10),
                       (0,-141,133,19,10)],METAL)
                with local(angles=(0,0,22.5)):
                    gem((0,-112,96),15,31,22,SOLAR)
                    gem((0,-160,155),11,11,10,GLINT)
    disc((0,-122,494),78,23,[COPPER,GOLD,IRON],8,0)
    seal((0,-142,494),47,SOLAR,METAL,1.18)
    for s in SIGNS:
        tube([(s*x,-143,z+494) for x,z in [(28,39),(48,21),(39,0),(54,-18),(32,-34)]],
             4,FLAME,5)
    lathe([(587,40),(619,37),(637,19),(646,13)],[BRASS,GOLD,GLINT],8)
    ring((0,0,660),32,9,BRASS,FACE,12,sides=5)


def crozier():
    lathe([(-616,3),(-542,24),(-520,25),(-508,19),(-177,15),(-159,17),
           (144,17),(156,18),(465,23),(495,37),(517,34),(533,28),(581,45)],
          [GOLD,COPPER,GLINT,BRONZE,BRASS,NAVY,GOLD,BRONZE,BRASS,GOLD,COPPER,GLINT],10)
    for start,end in [(-503,-175),(154,482)]:
        for i,col in enumerate((CREAM,BRASS)):
            braid(18,start,end,1.5,8,col,26,i*pi)
    for z in [-141,-120,106,127]:
        ring((0,0,z),18,4.4,GOLD,n=10,sides=5)
    seal((0,-28,510),23,FACET,METAL)
    seal((0,-20,-520),16,FACET,METAL,2)
    tube([(-8,0,556),(-82,0,586),(-151,0,643),(-182,0,733),(-165,0,817),
          (-106,0,884),(-43,0,906),(33,0,899),(93,0,856)],
         [32,28,21,17,16,15,12,9,1],GOLD,8)
    for s in SIGNS:
        for j in range(3):
            ray((s*(27+27*j),-9-j*9,538+j*19),s*(53-j*8),145-j*11,
                18,(BRASS,GLINT,CREAM,COPPER),-s*31)
    gem((0,0,735),44,92,42,FACET)
    gem((0,0,625),10,20,10,AQUA)
    # Mark the moving islands independently of material, keeping one rigid root.
    with local((0,0,735),actor="LeyGlassOrbit"):
        ring(O,127,7,GLINT,FACE,28)
        studs(O,127,8,13,SEA)
        ring(O,100,7,BRASS,(90,0,58),24)
        with local(angles=(0,0,58)):
            studs(O,100,4,15,ICE,45)


def handle(depth, height, color):
    with local(angles=(0,84 if height==64 else 80,0)):
        crossbar(depth,height,color)


def crossbar(depth, height, color):
    r = 17 if height == 97 else 21
    lathe([(-height,16),(-height+12,r),(height-12,r),(height,16)],color,{97:9,76:8,64:7}[height])
    for s in SIGNS:
        tube([(0,0,s*(height-8)),(0,-depth*.51,s*(height+16)),(0,-depth,s*height)],
             [16,13,19],BRONZE,7)


def spirit():
    handle(99,64,BRASS)
    tube([(-62,-96,11),(0,-98,32),(62,-96,-11)],15,GOLD,7)
    tube([(0,-94,32),(0,-144,60)],16,GOLD,8)
    with local((0,-201,60)):
        tube([(-136,0,-66),(-96,0,-41),(-63,0,-29)],6,BRASS,6)
        orb(O,(83,83,83),SEA,16)
        with local((0,0,0), (0,-31,0)):
            ring(O,86,5,AQUA,n=20)
            ring(O,118,7,GOLD,(67,0,0),26)
            ring(O,137,6,SILVER,(0,53,0),26)
            for s in SIGNS:
                with local((0,0,109*s), (0,0 if s==1 else 180,0)):
                    lathe([(-29,13),(-24,37),(-12,39),(-3,19),(15,14),(46,2)],
                          [BRONZE,GOLD,BRASS,SILVER,GLINT],8)
                    for a in range(0,360,90):
                        with local(angles=(0,0,a)):
                            tube([(0,-28,-18),(0,-68,-41),(0,-97,-78),
                                  (0,-96,-113),(0,-86,-141)],[7,6,5,4,1],GOLD,5)
        disc((0,-76,0),45,15,[TEAL,AQUA,ICE],12)
        seal((0,-93,0),26,FACET,FROST)
        ring(O,153,4,GOLD,FACE,32,start=36,span=266,sides=5)
        for pos,a in radial(8,153,offset=45):
            if a>302:
                break
            with local(angles=FACE):
                orb(pos,(8,8,8),ICE,6)
        for s in SIGNS:
            seal((s*137,-5,-69),14,FACET,METAL,2)


def shield(outline, center, profile, colors):
    """Nested mitred borders with a raised ridge and a convex panel surface."""
    rows = [[(x*scale, y+abs(x)*.12*scale, center+z*scale) for x,z in outline]
            for scale,y in profile]
    grid(rows,colors,0)


def buckler():
    handle(106,76,RED)
    outline = [(0,239),(116,201),(212,140),(204,5),(147,-117),
               (54,-211),(0,-286),(-54,-211),(-147,-117),(-204,5),(-212,140),(-116,201)]
    shield(outline,0,[(.93,-95),(1,-119),(.975,-142),(.87,-150),(.83,-142),
                      (.8,-147),(.75,-149),(.61,-163),(.15,-175)],
           [IRON,COPPER,BRASS,GLINT,IRON,RED,NAVY,INDIGO])
    for s in SIGNS:
        for x,z in [(168,120),(159,35),(125,-54),(91,-110),(49,-165)]:
            orb((s*x,-148+.11*x,z),(8,7,8),GOLD,6)
    with local((0,-175,23)):
        for i in range(12):
            with local(angles=(0,i*30,0)):
                quill([(0,0,41,12,5),(0,7,88,24,12),
                       (8,21,111,12,6),(0,31,188 if i==6 else 151-i%2*31,1,1)],METAL)
        disc((0,-9,0),85,19,[COPPER,GOLD,GLINT],16)
        studs((0,-25,0),70,12,6,BRONZE)
        disc((0,-25,0),58,41,[IRON,STEEL,SILVER],12,0)
        gem((0,-68,0),19,32,12,METAL)
    seal((0,-153,-202),20,SOLAR,METAL,2.1)


def aegis():
    handle(123,97,BRASS)
    outline = [(0,451),(109,337),(188,308),(214,359),(208,-218),(118,-313),
               (0,-432),(-118,-313),(-208,-218),(-214,359),(-188,308),(-109,337)]
    shield(outline,0,[(.94,-112),(1,-137),(.97,-159),(.905,-164),(.88,-151),
                      (.79,-155),(.745,-165),(.61,-169),(.51,-174),(.2,-190)],
           [IRON,BRONZE,BRASS,GLINT,BRONZE,GOLD,INK,TEAL,DEEP])
    for s in SIGNS:
        for i in range(3):
            x = s*(46+i*44)
            h = 317-i*49
            quill([(x*.8,-177,-h*.83,2,2),(x,-178,-h*.6,16,14),(x,-178,h*.62,15,12),
                   (x*.57,-179,h,1,1)], (SEA,GLINT,DEEP,BRONZE))
        tube([(s*x,-176+abs(x)*.08,z) for x,z in
              [(8,371),(109,268),(163,169),(163,-187),(95,-265),(7,-359)]],8,GOLD,6)
        for z in [-201,-95,10,115,223,317]:
            gem((s*196,-139,z),10,16,11,GLINT)
        for j in range(4):
            with local(scale=(s,1,1)):
                quill([(21,-199,10-22*j,8,6),(91,-191,64-38*j,46,16),
                       (164,-181,142-49*j,27,13),(191,-159,248-62*j,2,1)],METAL)
        ray((s*175,-132,250),s*7,138,20,METAL)
    disc((0,-207,35),88,18,[BRONZE,BRASS,GOLD],10)
    seal((0,-231,35),61,FACET,METAL,2.17)
    tube([(0,-154,370),(0,-186,221),(0,-192,25),(0,-187,-230),(0,-151,-357)],9,BRASS,6)
    tube([(0,-156,327),(0,-197,327)],12,BRASS,6)
    for z,w in [(327,26),(-138,13),(-196,10),(-298,27)]:
        seal((0,-190,z),w,FACET,METAL,1.91)


def drape(profile, colors, pleat, sweep, n=18):
    """Tailored double cloth. The lining follows the waved hem without a flat cap."""
    pts, faces = [], []
    m = len(profile)
    for side in (0,1):
        for k,(w,y,z,wrap,dip) in enumerate(profile):
            t = k/(m-1)
            for i in range(n+1):
                u = i*2/n-1
                fold = (1-abs(u)**3)*sin(3*pi*u+.72*t)*pleat*(.24+.76*t)
                pts.append((w*u+sweep*t*t, y-wrap*u*u+fold-16*side,
                            z+dip*abs(u)**1.6+fold*.36))
    stride = n+1
    half = m*stride
    for k in range(m-1):
        for i in range(n):
            a = k*stride+i
            ids = (a,a+1,a+1+stride,a+stride)
            c = colors[k] if i not in (0,n-1) else colors[-1]
            faces.append((ids,c))
            faces.append((tuple(j+half for j in reversed(ids)),colors[0]))
    loop = [*range(n), *range(n,half-stride,stride), *range(half-1,half-stride,-1),
            *range(half-stride,0,-stride)]
    for i,b in enumerate(loop):
        a = loop[i-1]
        faces.append(((b,a,a+half,b+half),colors[-1]))
    body(pts,faces,.53)
    return pts[:half]


def cape():
    cloth = drape([(108,-16,34,41,-14),(208,31,-43,111,-39),(236,59,-89,108,-49),
           (229,81,-115,85,-40),(218,104,-266,61,-22),(282,194,-501,97,32),
           (347,261,-701,122,98),(361,276,-745,115,93),(373,281,-766,118,105),
           (379,283,-815,114,113),(384,281,-832,112,117)],
          [RED,CORAL,GOLD,CREAM,CREAM,CHALK,BRASS,RED,CORAL,GOLD],36,-86)
    for s in SIGNS:
        for j in (3,6):
            tube([V(cloth[19*i+9+s*j])+V((0,2,0)) for i in range(3,8)],
                 [4.5,2.7,2.3,2.7,4.5],BRASS,5)
            for i in (4,5,8):
                with local(V(cloth[19*i+9+s*j]),(-14,0,180)):
                    gem((0,-3,0),12,24,8,GOLD)
    tube([(-139,78,-119),(-77,86,-110),(0,89,-99),(77,86,-110),(139,78,-119)],7,BRASS,6)
    with local((0,47,-48),(0,0,180)):
        disc(O,61,24,[COPPER,GOLD,GLINT])
        seal((0,-28,0),38,SOLAR,METAL,1.32)
        for s in SIGNS:
            tube([(s*x,y,z) for x,y,z in [(17,-19,-4),(93,-7,-43),(158,19,-34),
                  (213,78,-16)]],6,GOLD,6)
            for j in range(3):
                ray((s*(27+21*j),-44+j*4,-59),s*(161-j*13),123-j*19,
                    13,(GOLD,GLINT,BRASS,RED),s*17)
    tube([(30,150,-504),(30,252,-504)],21,BRASS,8)
    with local((30,239,-504),(-16,0,180)):
        for i in range(8):
            ray(O,i*45,129 if i%2==0 else 85,19,(RED,CORAL,BRASS,GOLD))
        disc((0,-12,0),53,18,[BRASS,GOLD,CORAL])
        seal((0,-31,0),25,SOLAR,METAL)


def mantle():
    drape([(121,-12,48,57,-25),(216,42,-72,117,-34),(244,81,-196,77,4),
           (271,131,-321,67,49),(267,138,-344,64,55),(258,149,-422,69,87),
           (256,152,-434,74,89)], [PINE,TEAL,TEAL,GLINT,PINE,GOLD],18,12)
    edge = drape([(102,7,67,52,-12),(190,67,24,118,-52),(269,91,-63,187,-46),
                  (302,117,-141,172,-11),(309,123,-158,162,-8),
                  (315,141,-193,149,11),(317,144,-206,140,14)],
                 [GOLD,JADE,TEAL,SILVER,PINE,GOLD],14,0)
    for s in SIGNS:
        for j in (2,4,6,8):
            with local(edge[19*2+9+s*j],(-22,0,180)):
                gem((0,-4,0),11,19,7,GLINT if j%4 else MINT)
        tube([(s*62,-31,17),(s*87,12,22),(s*133,39,-37),
              (s*148,91,-110),(s*147,144,-127)],13,GOLD,6)
    tube([(0,87,-125),(0,157,-170),(0,161,-206),(0,193,-325)],7,GOLD,6)
    tube([(0,155,-170),(0,185,-170)],13,SILVER,7)
    for a,b,c in zip(edge[-38:-20],edge[-37:-19],edge[-19:]):
        p,q = V(a),V(b)
        start = p.lerp(V(c),.52)
        tube([start+(q-p)*t+V((0,1.3,0)) for t in (.05,.42)],3,CREAM,4)
    for s in SIGNS:
        with local((s*147,136,-125),(0,0,180+s*19)):
            ribbon([(0,0,0),(0,-36,-127),(s*20,-69,-257),(-s*28,-118,-384),
                    (-s*12,-138,-463)],31,6,(GOLD,JADE,GLINT))
            for z in range(3):
                gem((-s*13,-125-z*5,-372-26*z),10,14,7,PEARL)
            seal((-s*12,-145,-471),26,FACET,METAL,1.85)
            seal(O,31,FACET,FROST)
    with local((0,155,-170),(0,0,180)):
        for s in SIGNS:
            for j in range(3):
                ray((s*(22+j*20),j*7,-26+j*10),s*(145-j*19),127-j*7,16,FROST,s*26)
        ring(O,59,8,GOLD,FACE,20)
        seal((0,-14,0),42,FACET,FROST,1.72)
        seal((0,-44,-154),19,FACET,METAL,2.1)


def reliquary():
    drape([(109,78,-249,10,0),(133,137,-364,28,-34),(141,176,-452,25,-20),
           (128,202,-493,36,-10),(141,253,-683,53,52),(149,262,-706,56,60),
           (158,277,-790,65,112),(160,279,-808,64,121)],
          [NAVY,INDIGO,GOLD,INDIGO,GLINT,NAVY,GOLD],19,21,10)
    with local((0,98,0),(0,0,180)):
        lathe([(-383,115,74),(-366,141,96),(-337,145,98),(-94,146,101),
               (-68,159,108),(-39,161,110),(6,113,97),(23,91,75)],
              [GOLD,BRASS,BRONZE,COPPER,GLINT,NAVY,GOLD],8,0,phase=.5)
        for s in SIGNS:
            tube([(s*58,57,-265),(s*91,109,-183),(s*112,142,-25),
                  (s*146,192,3)],18,BRONZE,7)
            tube([(s*103,-72,-359),(s*104,-75,-196),(s*106,-77,-48)],11,GOLD,6)
            with local((s*175,0,-184)):
                lathe([(-168,21),(-147,44),(-123,45),(-109,37),(101,37),
                       (121,45),(146,44),(165,28),(189,25)],
                      [BRASS,GOLD,GLINT,SEA,GLINT,GOLD,BRASS,BRONZE],8)
                for pos,a in radial(4,38,offset=45):
                    tube([(pos[0],pos[1],z) for z in (-127,126)],5,BRASS,5)
                gem((0,-36,3),19,96,12,FACET)
                ring((0,0,0),41,8,GOLD,n=12)
        disc((0,-101,-204),104,28,[COPPER,GOLD,IRON],12)
        ring((0,-134,-204),77,7,GLINT,FACE,16)
        seal((0,-142,-205),52,FACET,METAL,1.6)
        tube([(-15,-97,-361),(-17,-164,-467),(-17,-167,-579),
              (-25,-192,-684),(-25,-174,-748)],8,GOLD,6)
        for s in SIGNS:
            tube([(s*83,-25,-302),(s*113,-71,-454),(s*93-20,-124,-634),
                  (s*96-19,-145,-706)],5,GLINT,5)
        for z in [-472,-535,-577]:
            gem((-17,-169,z),22,30,9,ICE if z==-472 else GOLD)
        seal((-25,-198,-687),39,FACET,METAL,1.95)


def nectar():
    lathe([(-139,48),(-127,79),(-109,86),(-51,115),(1,108),(51,82),
           (79,31),(97,31),(105,47),(122,48),(129,32),(160,38),(167,30)],
          [BRASS,GOLD,HONEY,FLAME,HONEY,GLINT,HONEY,BRASS,GOLD,GLINT,CLAY,SAND],10,0,phase=.5)
    for pos,a in radial(5,0,offset=36):
        with local(angles=(0,0,a)):
            quill([(0,-80,-113,16,6),(0,-109,-59,13,9),(0,-102,6,6,4),
                   (0,-77,48,1,1)],METAL)
    for j in range(2):
        braid(37,76,103,2.1,5,CREAM if j else BRASS,32,pi*j)
    tube([(-27,-24,87),(-72,-29,107),(-103,-37,106),(-96,-57,78),
          (-72,-59,71),(-36,-44,87),(-23,-58,51),(-4,-95,5)],5,CREAM,6)
    for s in SIGNS:
        for i in range(4):
            gem((s*13-76+i*4,-65,31+i*13),7,14,6,GOLD,(0,s*32,0))
    tube([(-90,-65,22),(-65,-65,83)],3.5,GOLD,5)
    tube([(0,-88,-27),(0,-123,-27)],16,BRASS,6)
    with local((0,-119,-27)):
        for j in range(8):
            ray(O,j*45,65-j%2*17,10,METAL,relief=5)
        disc((0,-6,0),34,11,[BRASS,GOLD,RED],12)
        seal((0,-15,0),21,SOLAR,METAL,1.15)


def saltleaf():
    def flute(k,a):
        return 1+.067*cos(8*a), 0
    lathe([(-178,32),(-165,56),(-153,41),(-104,76),(-42,84),(9,64),(56,30),
           (104,24),(118,36),(133,37),(142,24),(159,25)],
          [STEEL,SILVER,DEEP,SEA,AQUA,SEA,TEAL,SILVER,PEARL,STEEL,JADE],16,.72,flute)
    for s in SIGNS:
        path = [(s*x,y,z) for x,y,z in [(0,-46,-158),(64,-43,-96),(77,-24,-53),
                (58,-34,-4),(17,-53,31),(-12,-34,61),(-20,-26,100)]]
        tube(path,[12,8,7,6,6,5,3],SILVER,6)
        for j in range(3):
            ray((s*(57+j*7),-41,-128+j*35),s*(38-j*22),78-j*6,14,
                (MINT,PEARL,JADE,PINE),s*19)
    braid(29,60,106,2.6,4.2,JADE,35)
    braid(29,60,106,2.6,3,SILVER,35,pi)
    seal((0,-89,-72),26,FACET,FROST,1.55)
    gem((0,0,173),28,44,28,FACET)
    for s in SIGNS:
        ray((s*20,0,118),s*20,68,11,FROST)


def crypt():
    lathe([(-207,13),(-199,21),(-184,14),(-79,15),(-62,20),(-48,16),
           (24,16),(34,31),(53,30),(64,19)],
          [STEEL,SILVER,STEEL,PEARL,SILVER,SAND,SILVER,STEEL,PEARL],8)
    for z,w in [(-174,85),(-111,68)]:
        ribbon([(w/2,0,z-12),(w/2,0,z+12)],w/2,13,(PEARL,SILVER,STEEL))
        gem((w-8,0,z+3),15,26,17,FROST)
    path = [(0,0,219),(37,0,206),(56,0,180),(63,0,134),(73,0,103),
            (97,0,78),(92,0,69),(48,0,65),(0,0,66)]
    tube(path+[(-x,y,z) for x,y,z in path[-2:0:-1]],15,SILVER,8,.68,True)
    tube([(s*x,-14,z) for s in (-1,1) for x,z in
          ([(82,84),(58,112),(46,175),(22,199)] if s<0 else
           [(22,199),(46,175),(58,112),(82,84)])],7,CREAM,6)
    ring((0,0,131),32,8,STEEL,FACE,12)
    for s in SIGNS:
        seal((s*76,-8,81),16,(CHALK,CREAM,SAND,CLAY),FROST,1.12)
    seal((0,-12,211),19,(CHALK,CREAM,SAND,CLAY),FROST,1.3)
    gem((0,0,185),14,33,13,FROST)
    seal((0,-24,53),22,(CHALK,CREAM,SAND,CLAY),FROST,1.38)
    for z in [-44,-25,-6,13]:
        ring((0,0,z),16,2.6,BRASS,n=8,sides=4)


def master():
    lathe([(-256,4),(-230,26),(-214,14),(-74,15),(-57,26),(-41,24),(-31,19),
           (31,20),(55,39),(73,28)],
          [GOLD,GLINT,BRONZE,BRASS,GOLD,COPPER,BRASS,GOLD,GLINT],10)
    tube([(0,-15,-218),(0,-15,-76)],5,GOLD,6)
    for j in range(3):
        w = (86,61,99)[j]
        z = -199+j*49
        ribbon([(w/2,0,z-17),(w/2,0,z+17)],w/2,15,(GLINT,BRASS,GOLD))
        gem((w-10,-9,z),17,23,17,METAL)
    with local((0,0,154)):
        ring(O,96,14,GOLD,FACE,24)
        ring(O,68,7,BRASS,FACE,24)
        for j in range(12):
            with local(angles=(0,j*30,0)):
                ray((0,0,45),0,99 if j%3==0 else 75,17,METAL)
                gem((0,-15,95),9,15,7,SEA if j%3==0 else GLINT)
        disc(O,49,11,[BRONZE,GOLD,GLINT],12)
        seal((0,-14,0),37,FACET,METAL,1.46)
    seal((0,-27,20),17,FACET,METAL,2.1)


def sculpt():
    for i,fn in enumerate((sunrise, diadem, hood, hammer, crozier, falchion, aegis,
                           buckler, spirit, cape, mantle, reliquary, nectar, saltleaf, crypt, master)):
        angle = (0,0,0,-9,11,-12,7,-5,0,0,0,0,0,0,0,-8)[i]
        with local(angles=(9 if i==4 else 0,0,angle),actor=record(i)["node"]):
            fn()
    for mat,corners in BATCH.pop("LeyGlassOrbit").items():
        BATCH[record(4)["node"]][mat].extend((p,n,c,-1) for p,n,c,_ in corners)
    for name,batches in BATCH.items():
        print(name, sum(len(v)//3 for v in batches.values()), "tris",
              sum(len({(p,n) for p,n,c,b in v}) for v in batches.values()), "vertices")


def chunk(tag, data):
    return struct.pack(">I",len(data))+tag+data+struct.pack(">I",zlib.crc32(tag+data))


def png(image):
    h,w,c = image.shape
    assert c == 4 and image.dtype == np.uint8
    head = struct.pack(">IIBBBBB",w,h,8,6,0,0,0)
    # Sub filter for smooth backgrounds, plus lossless compression.
    pixels = np.diff(image,axis=1,prepend=np.zeros((h,1,c),"u1"))
    raw = b"".join(b"\1"+row.tobytes() for row in pixels)
    for level in range(9,0,-1):
        block = chunk(b"IDAT",zlib.compress(raw,level))
        data = b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",head)+block+chunk(b"IEND",b"")
        if all(chr(n).encode() not in data for n in (8211,8212)):
            return data
    raise ValueError("Check PNG stream")


def maps(pack):
    base = np.full((512,512,4),255,"u1")
    for j,key in enumerate(PALETTE):
        x,y = 64*(j%8),64*(j//8)
        base[y:y+64,x:x+64,:3] = list(bytes.fromhex(key[-6:]))
    normal = np.empty_like(base)
    normal[:] = [128,128,255,255]
    mask = np.zeros_like(base)
    pack.doc.update(images=[],textures=[])
    for index,(name,image) in enumerate(zip(("BaseColor","Normal","DyeMask"),(base,normal,mask))):
        data = png(image)
        views = pack.doc["bufferViews"]
        pack.doc["images"].append(dict(name=name,mimeType="image/png",bufferView=len(views)))
        pack.doc["textures"].append(dict(source=index))
        views.append(dict(buffer=0,byteOffset=len(pack.binary),byteLength=len(data)))
        pack.binary.extend(data)
        pack.binary.extend(bytes(-len(data)%4))
    for mat in pack.doc["materials"]:
        mat.update(doubleSided=True,normalTexture=dict(index=1),extras=dict(dyeMaskTexture=2))
        mat["pbrMetallicRoughness"].update(baseColorTexture=dict(index=0),baseColorFactor=[1]*4)
        if "emissiveFactor" in mat:
            mat.update(emissiveTexture=dict(index=0))


def swatches(corners, mat):
    """Recover the undimmed enamels from the cast kit's vertex lighting."""
    pos, normals, rgb, joints = map(np.array,zip(*corners))
    level = .93+.058*normals[:,2]+.032*np.sin(pos @ [.011,.017,.024])
    choices = [j for j,c in enumerate(PALETTE) if loom.pigment(c)[0]==mat]
    paint = np.array([loom.pigment(PALETTE[j])[1]*255 for j in choices])
    predicted = np.minimum(level[:,None,None]*paint,255)
    error = np.linalg.norm(rgb[:,None,:]-predicted,axis=2).reshape(-1,3,len(choices)).mean(axis=1)
    assert error.min(axis=1).max()<2.1
    return np.repeat(np.array(choices)[error.argmin(axis=1)],3)


def basis(array):
    return np.array(array)[:,[0,2,1]]*[1,1,-1]


def unit(x):
    return x/np.linalg.norm(x,axis=1,keepdims=True)


def orbit(pack, prim, points, normals, tangent, moving):
    # Two harmonic weights reconstruct rotation around the local vertical.
    # No extra scene nodes. Frame zero also serves rigid-only renderers.
    targets = []
    axis = basis([kit.rotation(9,0,11) @ V((0,0,1))])[0]
    for quarter in (False,True):
        target = {}
        for name,src in (("POSITION",points),("NORMAL",normals),("TANGENT",tangent[:,:3])):
            delta = src-np.outer(src @ axis,axis)
            delta[~moving] = 0
            if quarter:
                delta = np.cross(axis,delta)
            target[name] = pack.accessor(delta,"VEC3",bounds=name=="POSITION")
        targets.append(target)
    prim["targets"] = targets


def primitive(pack, mat, corners, staff):
    vertices = {}
    indices = [vertices.setdefault((p,n,j,c),len(vertices))
               for (p,n,_,j),c in zip(corners,swatches(corners,mat))]
    assert len(vertices)<65536
    p,n,j,c = zip(*vertices)
    points,normals = basis(p)*.001,unit(basis(n))
    ref = np.zeros_like(normals)
    ref[np.arange(len(n)),np.abs(normals).argmin(axis=1)] = 1
    tangent = np.column_stack((unit(np.cross(ref,normals)),np.ones(len(n))))
    tile = np.column_stack((np.array(c)%8,np.array(c)//8))
    # One padded square per pigment. Keep the four dye channels at zero.
    uv = (tile+.5+.31*np.sin(points @ [[7,1],[1,5],[2,3]]))/8
    attrs = dict(POSITION=pack.accessor(points,"VEC3",bounds=True),
                 NORMAL=pack.accessor(normals,"VEC3"),TANGENT=pack.accessor(tangent,"VEC4"),
                 TEXCOORD_0=pack.accessor(uv,"VEC2"))
    prim = dict(attributes=attrs,indices=pack.accessor(indices,"SCALAR",5123),material=mat)
    if staff:
        orbit(pack,prim,points,normals,tangent,np.array(j)==-1)
    return prim


def animate(pack, mesh, index):
    mesh.update(weights=[0.,0.],extras=dict(targetNames=["HaloCos","HaloSin"]))
    t = np.linspace(0,6,97)
    angle = t*tau/6
    weights = np.column_stack((np.cos(angle)-1,np.sin(angle)))
    weights[-1] = weights[0]
    sampler = dict(input=pack.accessor(t,"SCALAR",bounds=True),
                   output=pack.accessor(weights.ravel(),"SCALAR"),interpolation="LINEAR")
    channel = dict(sampler=0,target=dict(node=index,path="weights"))
    pack.doc["animations"] = [dict(name="LeyGlassOrbit",channels=[channel],samplers=[sampler])]


def export():
    pack = loom.Pack()
    maps(pack)
    items = {}
    for i,(item,code,group) in enumerate(CATALOG):
        entry = items[item] = record(i)
        name = entry["node"]
        pack.node(name,mesh=i,translation=[0,0,0],extras=dict(item_id=item,**entry))
        prims = [primitive(pack,m,b,i==4) for m,b in sorted(BATCH[name].items())]
        mesh = dict(name=name,primitives=prims)
        if i==4:
            animate(pack,mesh,i)
        pack.doc["meshes"].append(mesh)
    pack.doc.update(scene=0,scenes=[dict(name="Couture",nodes=list(range(16)))],
                    buffers=[dict(byteLength=len(pack.binary))])
    doc = json.dumps(pack.doc,separators=(",",":")).encode()
    doc += b" "*(-len(doc)%4)
    size = 28+len(doc)+len(pack.binary)
    print("GLB",size,"bytes")
    assert size<=2621440
    PACK.write_bytes(struct.pack("<4sIII4s",b"glTF",2,size,len(doc),b"JSON")+doc+
                     struct.pack("<I4s",len(pack.binary),b"BIN\0")+pack.binary)
    meta = dict(pack=PACK.name,rig_revision=kit.REVISION,atlas="textures/"+ICONS.name,
                grid=[4,4],cell_px=[256,256],origin="top_left",uv_order="u0,v0,u1,v1",items=items)
    META.write_text(json.dumps(meta,indent=2)+"\n")


def verify():
    tris = check_coplanar.parse_glb_triangles(PACK)
    hits = check_coplanar.scan_triangles(tris)
    print(PACK.name,len(tris),"triangles,",sum(map(len,hits.values())),"coplanar overlapping triangle pairs")
    assert not hits, [(k,v[:2]) for k,v in hits.items()]
    assert len({name for name,*_ in tris})==16
    assert PACK.stat().st_size<=2621440
    for path in (PACK,META):
        assert all(chr(n).encode() not in path.read_bytes() for n in (8211,8212))



def studio(draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(PACK))
    scene = bpy.context.scene
    scene.frame_set(0)
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.color = (.32,.42,.61)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4 if draft else 32
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    if sys.platform=="darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        devices = prefs.get_devices_for_type("METAL")
        if any(d.type=="METAL" for d in devices):
            prefs.compute_device_type = "METAL"
            for d in devices:
                d.use = d.type=="METAL"
            scene.cycles.device = "GPU"
    scene.render.film_transparent = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "8"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Very High Contrast"
    scene.view_settings.exposure = -.83
    scene.camera = link(bpy.data.cameras.new("Portrait"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.sensor_fit = "HORIZONTAL"
    scene.camera.location = (0,-28,0)
    scene.camera.rotation_euler.x = pi/2
    for name in ("Aether","Lantern"):
        shader = bpy.data.materials[name].node_tree.nodes["Principled BSDF"]
        shader.inputs["Emission Strength"].default_value = 3.6
    for pos,power,tint,extent in [
            ((-6,-8,9),3100,(1,.80,.61),5.5),((6,-6,4),1600,(.58,.81,1),5),
            ((-4,4,5),3150,(.39,.9,1),4),((5,4,7),3700,(1,.66,.32),4.4),
            ((1,-5,-5),380,(1,.71,.56),5)]:
        lamp = link(bpy.data.lights.new("Softbox","AREA"))
        lamp.location = V(pos)
        lamp.rotation_euler = V(pos).to_track_quat("Z","Y").to_euler()
        lamp.data.energy,lamp.data.color,lamp.data.size = power,tint,extent
    return scene


def exposure(scene,path,w,h,scale):
    scene.camera.data.ortho_scale = scale
    scene.render.resolution_x,scene.render.resolution_y = w,h
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    # OIIO reads associated alpha. Keep the supersampled exposure in memory.
    src = oiio.ImageInput.open(str(path))
    image = src.read_image(format=oiio.FLOAT)
    src.close()
    return image


def paint(image,mask,color):
    alpha = np.asarray(mask,dtype="f")[:,:,None]
    image[:] += (color-image)*alpha


def soften(image,radius,passes=1):
    for _ in range(passes):
        for axis in (0,1):
            values = np.swapaxes(image,0,axis)
            pad = np.pad(values,((radius+1,radius),(0,0)))
            acc = np.cumsum(pad,axis=0)
            span = radius*2+1
            image = np.swapaxes((acc[span:]-acc[:-span])/span,0,axis)
    return image


def backdrop(k):
    y,x = np.indices((256*k,256*k),dtype="f")
    x,y = (x+.5)/k-128,(y+.5)/k-128
    u,v = abs(x),abs(y)
    r = np.hypot(x,y)
    light = np.exp(-((x+14)**2+(y+27)**2)/13600)
    frame = np.array([4,13,26],"f")+light[:,:,None]*np.array([16,80,78],"f")
    gold = np.array([173,114,49],"f")+np.cos((x+y)*.039)[:,:,None]*[52,51,38]
    edge = np.maximum(u,v)
    edge = np.maximum(edge,(u+v+19)*.5)
    paint(frame,edge>118,[12,21,28])
    paint(frame,(edge>121)&(edge<123),gold)
    paint(frame,(edge>117)&(edge<118),gold*.68)
    paint(frame,edge>125,[4,10,19])
    paint(frame,(abs(r-102)<.55)|(abs(r-98)<.34),[38,85,87])
    for j in range(24):
        a = j*tau/24
        z,w = y*cos(a)+x*sin(a),x*cos(a)-y*sin(a)
        paint(frame,(abs(w)+abs(z-100)*.36<1.6),[101,126,109])
    paint(frame,(abs(u-v)+abs(u+v-211)*.59<8.5),gold)
    paint(frame,(abs(u-v)+abs(u+v-211)*.59<4),[88,48,31])
    paint(frame,(abs(u-v)+abs(u+v-211)*.59<2.1),[255,234,147])
    for a,b in [(u,v),(v,u)]:
        paint(frame,(abs(a-114)<.8)&(b>77)&(b<96),gold)
        paint(frame,(abs(a-114)+abs(b-74)*.7<2.3),gold)
    return frame


def composite(page,shot,k):
    alpha = shot[:,:,3]
    shadow = np.roll(soften(alpha,4*k,2),6*k,axis=0)*.79
    layer = page*(1-shadow[:,:,None])*(1-alpha[:,:,None])+shot[:,:,:3]*255
    return np.clip(layer+loom.halation(shot[:,:,:3],k)*1.45,0,255)


def save(path,image,k):
    h,w,_ = image.shape
    rgb = image.reshape(h//k,k,w//k,k,3).mean(axis=(1,3))
    rgba = np.full((h//k,w//k,4),255,"u1")
    rgba[:,:,:3] = np.clip(np.rint(rgb),0,255).astype("u1")
    path.write_bytes(png(rgba))


def pose_icons():
    # Turn around the spindle, tip to show construction, then roll in the frame.
    poses = [(8,28,2),(-12,29,-6),(-46,7,-4),(-16,16,34),(-12,1,43),
             (20,12,35),(-20,9,11),(-11,14,-14),(-24,17,0),
             (165,9,-11),(-164,19,4),(160,9,-7),(12,11,14),(-14,12,-14),
             (-19,12,42),(-9,9,38)]
    for i,(turn,tip,roll) in enumerate(poses):
        obj = bpy.data.objects[record(i)["node"]]
        rot = kit.rotation(0,roll,0) @ kit.rotation(tip,0,0) @ kit.rotation(0,0,turn)
        pts = np.array([rot @ v.co for v in obj.data.vertices])
        lo,hi = pts.min(axis=0),pts.max(axis=0)
        scale = (1.59 if i==4 else 1.68)/max((hi-lo)[[0,2]])
        x,y = record(i)["atlas_cell"]
        center = V((2*x-3,0,3-2*y))-V((hi+lo)*.5)*scale
        obj.matrix_world = Matrix.LocRotScale(center,rot,V((scale,)*3))


def icons(draft):
    scene = studio(draft)
    pose_icons()
    k = 1 if draft else 3
    shot = exposure(scene,ICONS,1024*k,1024*k,8)
    frame = backdrop(k)
    final = np.empty(shot[:,:,:3].shape,"f")
    for x in range(4):
        for y in range(4):
            box = np.s_[y*256*k:(y+1)*256*k,x*256*k:(x+1)*256*k]
            cell = shot[box]
            py,px = np.where(cell[:,:,3]>.02)
            assert min(py.min(),px.min())>12*k and max(py.max(),px.max())<244*k
            final[box] = composite(frame,cell,k)
    save(ICONS,final,k)


def fitting(body):
    rig = kit.build_rig(body)
    sockets = kit.sockets(rig)
    points = kit.rest_points(body)
    for i in range(12):
        data = record(i)
        obj = bpy.data.objects[data["node"]]
        socket = data["rig_socket"]
        kit.attach_equipment(rig,obj,socket,data["coverage_mask"])
    bpy.context.view_layer.update()
    for i in range(12):
        data = record(i)
        obj = bpy.data.objects[data["node"]]
        socket = data["rig_socket"]
        joint,offset,angles = kit.SOCKETS[socket]
        scale = 1 if joint=="Head" else kit.BODIES[body]
        mat = kit.rotation(*angles).to_matrix().to_4x4()
        mat.translation = points[joint]+V(offset)*(.001*scale)
        assert obj.parent == sockets[socket]
        assert np.allclose(obj.matrix_world,mat,atol=1e-6)
        assert np.allclose(obj.matrix_basis,np.eye(4),atol=1e-6)
    print(body,"12/12 bind transforms within 1 micrometre")
    return rig


def mannequin():
    bpy.ops.import_scene.gltf(filepath=str(OUT/"hero_aegiswarden.glb"))
    hero = bpy.data.objects["SunCourier"]
    hero.parent = None
    hero.modifiers.clear()
    hero.matrix_world = Matrix.Identity(4)
    for obj in bpy.context.scene.objects:
        if obj.name.startswith("Icosphere"):
            obj.hide_render = True
    return hero


def hair_panels(obj):
    # The original Courier predates coverage groups. Its DyeMask uses RGBA
    # channels for skin, hair, primary and accent. Select complete hair islands.
    data = (OUT/"hero_aegiswarden.glb").read_bytes()
    n = struct.unpack_from("<I",data,12)[0]
    doc = json.loads(data[20:20+n])
    v = doc["bufferViews"][doc["images"][2]["bufferView"]]
    start = n+28+v["byteOffset"]
    image = data[start:start+v["byteLength"]]
    w,h = struct.unpack_from(">II",image,16)
    pos,stream = 8,bytearray()
    while pos<len(image):
        size,kind = struct.unpack_from(">I4s",image,pos)
        if kind==b"IDAT":
            stream.extend(image[pos+8:pos+8+size])
        pos += 12+size
    raw = np.frombuffer(zlib.decompress(stream),dtype="u1").reshape(h,1+4*w)
    assert np.all(raw[:,0]==1)
    hair = np.cumsum(raw[:,2::4],axis=1,dtype="u1")
    mesh = obj.data
    uv = mesh.uv_layers.active.data
    groups = {v.index:{v.index} for v in mesh.vertices}
    for edge in mesh.edges:
        a,b = edge.vertices
        if groups[a] is not groups[b]:
            if len(groups[a])<len(groups[b]):
                a,b = b,a
            groups[a].update(groups[b])
            for i in groups[b]:
                groups[i] = groups[a]
    side,upper = set(),set()
    for loop in mesh.loops:
        i = loop.vertex_index
        joint = max(mesh.vertices[i].groups,key=lambda g:g.weight).group
        u,v = uv[loop.index].uv
        if joint==6:
            side.update(groups[i])
        elif joint==5 and hair[int((1-v)*h)%h,int(u*w)%w]>127:
            upper.update(groups[i])
    return {"HAIR_SIDE":sorted(side),"HAIR_UPPER":sorted(upper-side)}


def reverse_view(actors,group):
    # Compose the reverse angles in a spare strip of the same Cycles exposure.
    turn = (164,194,139,159)[group]
    height = (.81,.985,1.47,.88)[group]
    ppm = (110,135,174,113)[group]
    rot = kit.rotation(9,0,0) @ kit.rotation(0,0,turn)
    target = V((225+group*450-900,0,790))/330
    focus = rot @ V((0,0,height))*ppm/330
    camera = Matrix.LocRotScale(target-focus,rot,V((ppm/330,)*3))
    for obj in actors:
        copy = obj.copy()
        bpy.context.scene.collection.objects.link(copy)
        copy.matrix_world = camera @ obj.matrix_world


def details(page,strip,k):
    y,x = (np.indices((140*k,140*k),dtype="f")+.5)/k-70
    radius = np.hypot(x,y)
    field = np.zeros((*radius.shape,3),"f")+[13,34,48]
    for i in range(4):
        x0 = i*450+225
        source = strip[220*k:360*k,(x0-70)*k:(x0+70)*k]
        x1 = i*450+380
        patch = page[98*k:238*k,(x1-70)*k:(x1+70)*k]
        paint(patch,radius<67,[6,15,27])
        paint(patch,radius<65,[202,159,94])
        paint(patch,radius<63,composite(field,source,k))


def lineup():
    fitting("Agile")
    fitting("Tall")
    for i in range(12,16):
        bpy.data.objects[record(i)["node"]].hide_render = True
    hero = mannequin()
    bpy.context.view_layer.update()
    for group,turn in enumerate((-6,-16,-16,3)):
        model = hero if group==0 else hero.copy()
        if group:
            bpy.context.scene.collection.objects.link(model)
        model.matrix_world = Matrix.Identity(4)
        if group==2:
            model.data = hero.data.copy()
            kit.tag_coverage(model,hair_panels(model))
            kit.set_coverage(model,record(2)["coverage_mask"])
        actors = [model]
        for i,(_,_,set_index) in enumerate(CATALOG):
            if group==set_index:
                obj = bpy.data.objects[record(i)["node"]]
                world = obj.matrix_world.copy()
                obj.parent = None
                obj.matrix_world = world
                actors.append(obj)
        reverse_view(actors,group)
        rot = kit.rotation(4,0,0) @ kit.rotation(0,0,turn)
        view = rot.to_matrix().to_4x4()
        pts = np.array([view @ (obj.matrix_world @ v.co) for obj in actors for v in obj.data.vertices])
        lo,hi = pts.min(axis=0),pts.max(axis=0)
        ppm = min(422/(hi[0]-lo[0]), 595/(hi[2]-lo[2]))
        print(SETS[group],round(ppm,2),"px/m")
        dx = 225+450*group-900-ppm*(hi[0]+lo[0])*.5
        dz = 500-733-ppm*lo[2]
        plate = Matrix.LocRotScale(V((dx,0,dz))/330,rot,V((ppm/330,)*3))
        for obj in actors:
            obj.matrix_world = plate @ obj.matrix_world


def niche(k,i):
    y,x = (np.indices((1000*k,450*k),dtype="f")+.5)/k
    x -= 225
    colors = [(139,68,31),(11,111,113),(64,74,151),(19,82,117)]
    radius = np.hypot(x,y-326)
    falloff = np.exp(-(x/212)**2-((y-374)/372)**2)
    panel = np.array([6,14,26],"f")+np.array(colors[i],"f")*falloff[:,:,None]
    edge = np.hypot(x,np.minimum(0,y-314))
    for r,w in [(206,.65),(200,1.3),(194,.45)]:
        paint(panel,(abs(edge-r)<w)&(y<749),[157,122,75])
    paint(panel,(abs(radius-158)<.66)|(abs(radius-164)<.38),[171,136,82])
    for j in range(32):
        a = j*tau/32
        u,v = x*sin(a)+(y-326)*cos(a),x*cos(a)-(y-326)*sin(a)
        paint(panel,(abs(v)+abs(u-161)*.23<1.6),[235,199,127])
    for r in (170,177,200):
        paint(panel,abs(np.hypot(x,(y-714)*5)-r)<3.8,[127,105,73])
    shade = .8*np.exp(-(x/122)**2-((y-723)/17)**2)
    panel *= 1-shade[:,:,None]
    mask = np.minimum(np.clip((y-77)/47,0,1),np.clip((781-y)/35,0,1))
    paint(panel,1-mask,[6,15,27])
    return panel


def captions(page,k):
    gold,cream = (233,186,106),(255,234,189)
    loom.inscription(page,k,900,50,"SOLVANE",43,cream,True,10)
    loom.inscription(page,k,900,89,"SUN-INK COUTURE",17,gold,False,6)
    for s in SIGNS:
        x = 900+193*s
        loom.star(page,k,x,49,6,12,gold)
        a,b = sorted((x+15*s,900+838*s))
        page[48*k:49*k,a*k:b*k] = gold
        loom.star(page,k,900+853*s,49,5,8,gold)
    src = oiio.ImageInput.open(str(ICONS))
    icons_rgb = src.read_image(format=oiio.UINT8)[:,:,:3]
    src.close()
    for group,name in enumerate(("Dawnbreak Initiate","Sun-Dew Artisan","Valdoria Vanguard","Bell-Archon Relic")):
        x = 225+450*group
        loom.inscription(page,k,x,799,name,31,cream)
        indices = [i for i,(_,_,g) in enumerate(CATALOG) if g==group]
        for j,index in enumerate(indices):
            col,row = record(index)["atlas_cell"]
            cell = icons_rgb[256*row:256*row+256,256*col:256*col+256]
            left = (x+(j-1)*134-64)*k
            thumb = cell if k==2 else cell.reshape(128,2,128,2,3).mean(axis=(1,3))
            page[838*k:966*k,left:left+128*k] = thumb
        if group<3:
            page[790*k:966*k,(x+225)*k:(x+226)*k] = (95,76,58)


def showcase(draft):
    scene = studio(draft)
    lineup()
    k = 1 if draft else 2
    scene.camera.location.z = 290/330
    shot = exposure(scene,PLATE,1800*k,1580*k,1800/330)
    page = np.hstack([niche(k,i) for i in range(4)])
    assert not shot[560*k:680*k,:,3].any()
    page = composite(page,shot[580*k:],k)
    details(page,shot[:580*k],k)
    captions(page,k)
    save(PLATE,page,k)


def motion(body):
    rig = fitting(body)
    pieces = [bpy.data.objects[record(i)["node"]] for i in range(12)]
    bind = [o.matrix_world.copy() for o in pieces]
    actions = kit.attach_actions(rig)
    error,count = 0,0
    for name,action in actions.items():
        rig.animation_data.action = action
        rig.animation_data.action_slot = action.slots[0]
        for frame in range(kit.CLIPS[name].end+1):
            bpy.context.scene.frame_set(frame)
            for obj,rest in zip(pieces,bind):
                bone = rig.pose.bones[obj.parent.parent_bone]
                want = bone.matrix @ bone.bone.matrix_local.inverted() @ rest
                delta = np.array(want)-np.array(obj.matrix_world)
                error = max(error,np.abs(delta).max())
                count += 1
    print(body,len(actions),"actions",count,"attachment matrices, max error",error)
    assert error<2e-6


def verify_files():
    verify()
    data = PACK.read_bytes()
    length = struct.unpack_from("<I",data,12)[0]
    doc = json.loads(data[20:20+length])
    items = json.loads(META.read_text())["items"]
    assert doc["scenes"][doc["scene"]]["nodes"]==list(range(16))
    assert len(items)==len(doc["nodes"])==len(doc["meshes"])==16
    assert {tuple(e["atlas_cell"]) for e in items.values()}=={(i%4,i//4) for i in range(16)}
    for i,(item,_,_) in enumerate(CATALOG):
        entry = items[item]
        assert entry==record(i)
        root = doc["nodes"][i]
        assert root["mesh"]==i and root["name"]==entry["node"]
        matrix = np.array(check_coplanar.node_matrix(root)).reshape(4,4)
        assert np.array_equal(matrix,np.eye(4))
    for path,w,h in ((ICONS,1024,1024),(PLATE,1800,1000)):
        raw = path.read_bytes()
        assert struct.unpack_from(">IIBB",raw,16)==(w,h,8,6)
        assert all(chr(n).encode() not in raw for n in (8211,8212))
        print(path.name,len(raw),"bytes",w,h,"RGBA8")
    studio(True)
    for body in kit.BODIES:
        motion(body)


def main():
    args = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
    if "--verify" in args:
        verify_files()
        return
    if "--render" not in args:
        sculpt()
        export()
    verify()
    if "--mesh" in args:
        return
    draft = "--draft" in args
    if "--plate" not in args:
        icons(draft)
    if "--icons" not in args:
        showcase(draft)


if __name__=="__main__":
    main()
