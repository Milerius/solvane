"""Dawnbreak Isle | The Broken Chorus. Blender 5.3.1, factory startup, background.

blender -b -t 10 --factory-startup --python-exit-code 1 -P tools/blender/build_dawnbreak_cast.py
Use -- --mesh to skip Cycles or -- --draft for a small proof.
Use -- --lipsync after both cast exports to photograph the packed jaw flags.
Sculpt in rig millimetres. The final plate photographs a fresh import of the GLB.
"""
import json
import struct
import sys
from collections import defaultdict
from contextlib import contextmanager
from functools import lru_cache
from math import atan2, cos, pi, radians, sin, sqrt, tau
from pathlib import Path

import blf
import bpy
import imbuf
import numpy as np
import OpenImageIO as oiio
from mathutils import Euler, Matrix, Quaternion, Vector as V

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/runtime"
sys.path.insert(0, str(HERE))
import solvane_rig_kit as kit

GLB = OUT / "dawnbreak_cast_pack.glb"
PLATE = OUT / "dawnbreak_cast_preview.png"
ELDER, ECHO, BOSS = "NPC_ElderBellkeeper", "Mob_HollowEcho", "Mob_BellArchon_Boss"
ORBIT, COUNTER, VORTEX, SHELL = "Meridian", "Countertone", "Undertow", "Hollow_Bell"
SURFACES = [
    ("Sunweave", .035, .57, None), ("Ormolu", .54, .31, None),
    ("Aether", .08, .20, [.10, .93, 1.]), ("Lantern", .09, .25, [1., .48, .07]),
    ("Moonstone", .18, .24, None), ("Blued steel", .45, .37, None),
]
INK, DEEP, TEAL, JADE, MINT = "121627", "0e2634", "09505a", "168887", "7bd7bf"
SHADE, LINEN, IVORY, MILK = "ae7350", "e5bb83", "ffe3b2", "fff7d7"
BRASS, GOLD, EDGE, UMBER, COPPER = "mbe692e", "mf7ad41", "mffe39a", "m602c22", "m91421b"
PLUM, SAGE, SILVER, PEARL = "532331", "74a385", "b6c8c0", "fff8e6"
ONYX, STEEL, SLATE, BLUE = "s101329", "s283350", "s50617a", "s24737c"
SEA, AZURE, ICE, RAY = "j11718d", "j40dfec", "jbafff7", "jfbffea"
AQUA, FIRE = "a61ffff", "ffff684"
LEATHER, RUST, CORD = "412031", "aa4727", "ef943e"
FACE, BLUSH, SUN, LIP = "bd6040", "d9744d", "ffae6c", "812e28"
O = (0, 0, 0)
SIGNS = (-1, 1)
BATCH = defaultdict(lambda: defaultdict(list))
MOUTHS = {}
MODEL = Matrix.Identity(4)
ACTOR, JOINT = ELDER, "Hips"


@contextmanager
def local(at=O, angles=O, scale=(1, 1, 1), joint=None, actor=None):
    global MODEL, JOINT, ACTOR
    save = MODEL, JOINT, ACTOR
    r = Euler(tuple(map(radians, angles))) if isinstance(angles, tuple) else angles
    MODEL = MODEL @ Matrix.LocRotScale(V(at), r, V(scale))
    JOINT, ACTOR = joint or JOINT, actor or ACTOR
    try:
        yield
    finally:
        MODEL, JOINT, ACTOR = save


@lru_cache(None)
def pigment(code):
    mat = 0
    if len(code) == 7:
        mat = dict(m=1, a=2, f=3, j=4, s=5)[code[0]]
    rgb = np.array(list(bytes.fromhex(code[-6:]))) / 255
    return mat, np.where(rgb <= .04045, rgb / 12.92, ((rgb + .055) / 1.055)**2.4)


def body(pts, polys, polish=.0):
    """Orient a closed island by volume. Split metallic creases but share soft normals."""
    points = [MODEL @ V(p) for p in pts]
    tris = []
    for indices, col in polys:
        for i in range(1, len(indices)-1):
            a, b, c = indices[0], indices[i], indices[i+1]
            n = (points[b]-points[a]).cross(points[c]-points[a])
            if n.length_squared < 1e-8:
                raise ValueError((ACTOR, JOINT, points[a], points[b], points[c]))
            tris.append(((a, b, c), col, n))
    volume = sum(n.dot(points[ids[0]]-points[0]) for ids, _, n in tris)
    assert abs(volume) > .001
    neighbors = defaultdict(list)
    for ids, col, n in tris:
        n.normalize()
        if volume < 0:
            n.negate()
        for i in ids:
            neighbors[i].append(n)
    bone = kit.JOINTS.index(JOINT)
    for ids, col, n in tris:
        mat, base = pigment(col)
        out = BATCH[ACTOR][mat]
        for i in (ids if volume > 0 else ids[::-1]):
            norm = n
            if polish:
                adjacent = [d for d in neighbors[i] if d.dot(n) > polish]
                norm = sum(adjacent, V()).normalized()
            p = points[i]
            value = .93 + .058*norm.z + .032*sin(.024*p.z + .011*p.x + .017*p.y)
            rgb = tuple(np.clip(np.rint(base * value * 255), 0, 255).astype(int))
            out.append((tuple(p), tuple(round(j, 4) for j in norm), rgb, bone))


def grid(rows, colors, smooth=.56, wrap=True, circuit=False):
    """Loft cross sections. Optional closure along the other axis makes a hollow tube."""
    n, m = len(rows[0]), len(rows)
    pts = sum(rows, [])
    faces = []
    for k in range(m if circuit else m-1):
        for i in range(n if wrap else n-1):
            a, b = k*n, ((k+1)%m)*n
            j = (i+1)%n
            col = colors(k, i) if callable(colors) else colors[k] if isinstance(colors, list) else colors
            faces.append(((a+i, a+j, b+j, b+i), col))
    if not circuit:
        for k in (0, m-1):
            if n<=5:
                ids = tuple(range(k*n,k*n+n))
                faces.append((ids if k else ids[::-1],faces[-1 if k else 0][1]))
                continue
            mid = sum(map(V, rows[k]), V())/n
            pts.append(mid)
            for i in range(n):
                pair = (k*n+i, k*n+(i+1)%n)
                faces.append(((*pair[::1 if k else -1], len(pts)-1), faces[-1 if k else 0][1]))
    if not wrap:
        for i in (0, n-1):
            side = list(range(i,m*n,n))
            for k in range(m//2-1):
                ids = (side[k],side[k+1],side[-2-k],side[-1-k])
                faces.append((ids[::-1] if i else ids, faces[i and n-2][1]))
    body(pts, faces, smooth)


def lathe(profile, color, n=12, smooth=.55, warp=None, phase=0, circuit=False):
    rows = []
    for k, row in enumerate(profile):
        z, w = row[:2]
        d = row[2] if len(row) >= 3 else w
        x, y = row[3:] if len(row) == 5 else (0, 0)
        ring = []
        for i in range(n):
            angle = tau*(i+phase)/n
            r, h = warp(k, angle) if warp else (1, 0)
            ring.append((x + w*r*sin(angle), y - d*r*cos(angle), z+h))
        rows.append(ring)
    grid(rows, color, smooth, circuit=circuit)


def orb(p, radii, col, n=10, smooth=.4, angles=O):
    w, d, h = radii
    with local(p, angles):
        lathe([(h*z, w*r, d*r) for z, r in
               [(-.98,.2),(-.67,.76),(0,1),(.67,.76),(.98,.2)]], col, n, smooth)


def tube(path, radius, col, n=7, smooth=.25, loop=False):
    """Parallel transport avoids twisting the section on braids and curved inlays."""
    pts = list(map(V, path))
    rows, prior = [], None
    for i, p in enumerate(pts):
        tangent = (pts[(i+1)%len(pts)]-pts[i-1]).normalized()
        if not loop and i in (0, len(pts)-1):
            tangent = (pts[1]-p if i == 0 else p-pts[i-1]).normalized()
        if not prior:
            ref = V((0, 0, 1)) if abs(tangent.z)<.9 else V((1, 0, 0))
            u = tangent.cross(ref).normalized()
        else:
            u = prior.rotation_difference(tangent) @ u
        v, prior = tangent.cross(u), tangent
        r = radius[i] if isinstance(radius, list) else radius
        rows.append([p + r*(cos(tau*j/n)*u + sin(tau*j/n)*v) for j in range(n)])
    grid(rows, col, smooth, circuit=loop)


def ring(p, radius, thick, col, angles=O, n=24, start=0, span=360, sides=6):
    with local(p, angles):
        t = [radians(start + span*i/n) for i in range(n + int(span != 360))]
        tube([(radius*sin(a), -radius*cos(a), 0) for a in t], thick, col, sides, .45, span == 360)


def shaft(a, b, profile, col, n=10, smooth=.52):
    v = V(b) - V(a)
    with local(a, V((0, 0, 1)).rotation_difference(v.normalized())):
        lathe([(f*v.length, r) for f, r in profile], col, n, smooth)


def fin(ridge, col, n=6, smooth=0):
    # Each row has centre x, depth, height, half width and half thickness.
    lathe([(z, w, d, x, y) for x, y, z, w, d in ridge], col, n, smooth)


def gem(p, w, h, d, colors=(ICE, AZURE, SEA, RAY), angles=O):
    if isinstance(colors, str):
        colors = (colors,)*4
    with local(p, angles):
        pts = [(0,0,-h),(w,0,0),(0,0,h),(-w,0,0),(0,-d,h*.12),(0,d,0)]
        faces = []
        for i, col in enumerate(colors):
            j = (i+1)%4
            faces.extend([((i,j,4),col), ((j,i,5),colors[3-i])])
        body(pts, faces)


def jewel(p, w, h, color=(ICE, AZURE, SEA, RAY), angles=O):
    with local(p, angles):
        gem(O, w, h, w*.49, (GOLD, EDGE, BRASS, COPPER))
        gem((0,-w*.38,0), .66*w, .71*h, w*.55, color)


def feather(rows, colors, smooth=0):
    """Swept blade with a raised medial ridge and contrasting cutting edges."""
    sections = []
    for x, y, z, w, d in rows:
        sections.append([(x+a*w, y+b*d, z) for a, b in
                         [(0,-1),(.80,-.33),(1,0),(0,.7),(-1,0),(-.80,-.33)]])
    grid(sections, lambda k,i:colors[i] if isinstance(colors, tuple) else colors, smooth)


def paired(fn):
    for sign in SIGNS:
        with local(scale=(sign,1,1)):
            fn(sign)


def pendant(x, y, z, length, size, color=ICE):
    tube([(x,y,z),(x,y,z-length)], 3.8, BRASS, 6)
    gem((x,y,z-length), size*.82, size, size*.78, GOLD)
    gem((x,y,z-length-size*1.48), size, size*1.65, size, color)


# Keep neutral translations and joint order from the couture kit. Bind the
# Elder in his lantern-bearing pose, with the prop weighted to the grip.
REST = {key: V(p) for key, _, p in kit.BIND}
PIVOT, TURN = {}, {}
GRIP = {}


def pose_keeper():
    targets = {"UpperArmR": (-135,-32,-178), "ForearmR": (-104,-168,71),
               "UpperArmL": (102,9,-198), "ForearmL": (77,-155,-117)}
    for index, (key, parent, _) in enumerate(kit.BIND):
        if not parent:
            PIVOT[key], TURN[key] = V(), Quaternion()
            continue
        PIVOT[key] = PIVOT[parent] + TURN[parent] @ (REST[key]-REST[parent])
        TURN[key] = TURN[parent]
        if key in targets:
            v = REST[kit.JOINTS[index+1]]-REST[key]
            TURN[key] = v.rotation_difference(V(targets[key]))
    for side in "LR":
        key, offset, _ = kit.SOCKETS["Socket_Hand"+side]
        GRIP[side] = PIVOT[key] + TURN[key] @ V(offset)


def robe():
    def drape(k, a):
        ripples = .047*cos(12*a+.17*k)+.027*cos(5*a)
        return (1 + ripples*min(1,(8-k)*.25), (1-min(k/7,1))*(23*cos(4*a)+27*cos(a)))
    lathe([(233,321,237),(251,324,238),(266,321,236),(289,317,235),(304,314,232),
           (530,235,192),(750,173,133),(867,160,119),(1068,221,141),(1197,189,132)],
          [INK,GOLD,DEEP,LINEN,TEAL,TEAL,DEEP,TEAL,JADE], 48, .46, drape)
    lathe([(748,187,154),(769,190,154),(808,173,142),(847,182,143),(862,181,142)],
          [BRASS,LEATHER,RUST,GOLD], 24)
    with local(joint="Chest"):
        lathe([(843,160,119),(1036,211,167),(1183,235,144),(1250,95,93)],TEAL,20)
        lathe([(1149,180,158),(1270,141,121),(1300,106,108)],[SAGE,TEAL],20)
    # The long double stole and split sunburst at the hem follow the skirt.
    for s in SIGNS:
        with local(scale=(s,1,1)):
            path = [(51,-254,159,9,6),(90,-249,214,65,21),(96,-240,259,63,20),
                    (92,-232,292,61,23),(73,-193,583,51,19),(53,-151,777,47,18)]
            fin(path,[GOLD,IVORY,SAGE,IVORY,IVORY],8,.5)
            for sign in SIGNS:
                tube([(x+sign*w*.78,y-d*.64,z) for x,y,z,w,d in path],4,BRASS,5)
            for x,y,z,w,h in [(88,-263,327,25,40),(77,-238,429,14,24)]:
                gem((x,y,z), w,h,8,GOLD)
            for i in range(3):
                x = 68+i*4
                y = -180-i*16
                z = 715-i*69
                tube([(x-30,y+1,z),(x,y-9,z-35),(x+31,y+4,z+3)],
                     [2,6,2], TEAL if i==0 else GOLD,5)
            for a in (41,70,100,130,165):
                with local(angles=(0,0,a)):
                    y = -1/sqrt((sin(radians(a))/300)**2+(cos(radians(a))/227)**2)
                    z = 344+24*cos(radians(a*4))+23*cos(radians(a))
                    fin([(0,y-18,z-57,2,2),(0,y,z,21,24),(0,y+35,z+134,2,3)],LINEN,4)
            for k in range(2):
                tube([(0,-163,805-k*16),(111,-137,765-k*24),(182,-77,745-k*19),
                      (198,19,773-k*19),(143,97,825-k*14)],6,GOLD if k else CORD)
    # Continuous gold running stitch just inside the twisted hem.
    for i in range(24):
        a = tau*(i+.5)/24
        r,h = drape(4,a)
        p = (312*r*sin(a),-232*r*cos(a),329+h)
        gem(p,9,16,8,GOLD,(0,0,i*15+7.5))
    jewel((0,-170,800),52,73)
    pendant(0,-201,756,97,24,AZURE)


def mantle():
    def edge(k, a):
        return 1+.021*cos(10*a), min(1,(9-k)*.2)*(-74*cos(2*a)-42*cos(4*a)+19*cos(a))
    with local(joint="Chest"):
        lathe([(1040,380,239),(1059,394,247),(1080,387,249),(1130,350,222),
               (1142,351,231),(1164,354,237),(1180,348,236),(1240,260,197),
               (1289,171,161),(1295,161,154)],
              [GOLD,TEAL,SAGE,BRASS,LINEN,IVORY,IVORY,IVORY,GOLD],48,.52,edge)
        for i in range(16):
            a = tau*i/16
            u = atan2(sin(a)*237, cos(a)*351)
            p = (349*sin(a),-234*cos(a),1182+edge(6,a)[1])
            with local(p, (0,0,u*180/pi)):
                jewel((0,-5,0),17,32, TEAL if i%2 else AZURE,(-25,0,0))
        for s in SIGNS:
            with local(scale=(s,1,1)):
                tube([(15,-246,968),(120,-242,1048),(215,-194,1158),
                      (283,-116,1212)], [5,7,6,4], GOLD)
                gem((274,-177,1185),30,48,18,BRASS,(-30,20,43))
        jewel((0,-266,952),51,72)
    # Shoulder folds lead to an embroidered back panel.
    with local((0,0,0),(0,0,180),joint="CloakTop"):
        feather([(0,-315,263,4,3),(0,-306,385,146,34),(0,-258,710,167,47),
                 (0,-244,1040,119,38)],(SAGE,GOLD,TEAL,TEAL,GOLD,SAGE))
        for s in SIGNS:
            tube([(0,-323,319),(s*109,-331,416),(s*134,-282,773),(s*75,-278,980)],
                 [4,7,6,4],IVORY)
        jewel((0,-307,695),67,145,TEAL)
        jewel((0,-347,701),28,68,ICE)
        jewel((0,-262,973),61,75)
        pendant(0,-328,359,97,19)


def boot(s):
    side = "L" if s>0 else "R"
    with local((170,0,0),(0,0,12),joint="Foot"+side):
        lathe([(0,90,145,0,-36),(23,98,152,0,-38),(34,98,152,0,-38),
               (82,94,144,0,-36),(113,84,108,0,-15),(138,78,79),
               (202,81,76),(223,90,85),(316,78,77)],
              [INK,BRASS,LEATHER,LEATHER,UMBER,LEATHER,GOLD,DEEP],14)
        tube([(-81,-100,95),(0,-141,114),(81,-100,95)],9,BRASS)
        jewel((0,-148,106),22,30,IVORY,(-43,0,0))
        with local(joint="Shin"+side):
            lathe([(205,65,65),(435,84,76)],INK,10)


def arm(side):
    shoulder, elbow, hand = [PIVOT[k+side] for k in ("UpperArm","Forearm","Hand")]
    with local(joint="UpperArm"+side):
        shaft(shoulder, elbow, [(-.1,97),(.52,114),(.98,108),(1.21,75)], [TEAL,DEEP,TEAL],14)
    with local(joint="Forearm"+side):
        shaft(elbow,hand,[(-.33,86),(.16,104),(.48,109),(.53,114),(.68,115),(.74,110),
                          (.78,69),(.98,54),(1.05,53)],
              [TEAL,TEAL,BRASS,IVORY,GOLD,DEEP,LEATHER,BRASS],16)
        with local(elbow,V((0,0,1)).rotation_difference((hand-elbow).normalized())):
            for i in range(10):
                with local(angles=(0,0,i*36)):
                    gem((0,-114,126),12,16,6,TEAL)
                    gem((0,-108,82),8,13,6,GOLD)
        if side=="L":
            rope(hand,elbow)
    with local(GRIP[side],joint="Hand"+side):
        delta = hand-GRIP[side]
        shaft(delta,O,[(-.08,46),(.15,49),(.61,58),(1,46)], [UMBER,LEATHER,FACE],10)
        if side=="R":
            orb((-19,17,0),(48,42,66),LEATHER)
            for i in range(4):
                z = 38-i*26
                tube([(-46,2,z),(-47,-27,z+4),(-26,-42,z+5),(10,-39,z+2),
                      (24,-20,z-2)], [16,17,16,14,10],[LEATHER,RUST,FACE,BLUSH],8)
            tube([(39,15,23),(43,-16,38),(11,-44,27)], [25,21,15],[LEATHER,BLUSH],8)
        else:
            orb((2,0,0),(49,47,61),LEATHER)
            for i in range(4):
                x = i*21-29
                tube([(x,-14,-9),(x+3,-35,-53+i*4),(x-7,-49,-80+i*6),
                      (x-19,-42,-92+i*7)],[14,14,12,7],[LEATHER,BLUSH,FACE],7)
            tube([(-22,-29,19),(-51,-43,-6),(-58,-45,-34)], [24,19,11],[LEATHER,SUN])


def rope(hand, elbow):
    with local(hand,V((0,0,1)).rotation_difference((hand-elbow).normalized())):
        for i in range(3):
            ring((0,0,-52+i*31),86,14,[CORD,"ffcc77",CORD][i],(6,-6,0),16)
        path = []
        for i in range(54):
            a = i*tau/18
            path.append((96*sin(a),-96*cos(a),-61+i*1.57+7*sin(8*a)))
        tube(path,5,"9d4220",5)
    x,y,z = hand
    knot = V((x+54,y-81,z+27))
    orb(knot,(41,33,33),CORD,9)
    ring(knot,34,10,LINEN,(77,25,8),12)
    for s in SIGNS:
        tip = knot+V((53+s*40,-26,-161+s*38))
        tube([knot,knot+V((s*34+19,-14,-38)),tip+V((4,0,28)),tip],
             [16,16,14,10],[CORD,"c66626",CORD])
        for j in range(5):
            offset = V(((j-2)*10,6*sin(j),-37-15*cos(j*2.7)))
            tube([tip,tip+offset*.55+V((6,-5,0)),tip+offset],[5,4,1],LINEN if j%2 else CORD,5)


def face_side(s):
    orb((143,-5,1374),(38,28,52),BLUSH,10,angles=(12,28,0))
    orb((155,-27,1378),(16,7,26),LIP,8,angles=(0,24,0))
    ring((158,-24,1338),16,5,GOLD,(90,0,0),10)
    pendant(158,-25,1324,23,11,AZURE)
    # Hooded almond eyes, catchlights and crow's feet.
    with local((60,-136,1397),(-5,0,23)):
        orb(O,(41,8,19),LIP,10)
        orb((0,-4,0),(33,8,13),IVORY,10)
        orb((-6,-12,0),(13,5,14),TEAL,10)
        orb((-6,-16,2),(8,3,11),INK,8)
        orb((-10,-20,6),(3,2,3),MILK,6)
        tube([(-38,-10,-2),(-14,-16,11),(13,-14,12),(32,-9,6),(47,-6,12)],
             [1,4,4,3,1],LEATHER,5)
        for i in range(2):
            tube([(20,-6,-17-i*7),(41,-6,-9-i*9),(57,1,-5-i*11)],[1,2.4,.7],LIP,5)
        tube([(-42,-9,33),(-23,-19,37),(7,-17,39),(41,-11,33),(75,5,42)],
             [8,18,18,11,1],[SILVER,MILK,PEARL,IVORY],8)
    fin([(82,-112,1285,5,4),(113,-97,1332,28,23),(125,-69,1449,32,29),
         (94,-22,1504,32,36)],PEARL,8,.35)
    fin([(145,-115,1230,2,2),(119,-152,1255,25,23),(71,-178,1302,39,31),
         (29,-184,1318,32,28),(14,-172,1331,10,5)],[SILVER,PEARL,MILK,PEARL],10,.43)


@contextmanager
def chin_band(below, width, depth, above=0):
    """Bind the forward chin and short central whiskers in local sculpt coordinates."""
    skin = BATCH[ACTOR][0]
    start, inverse = len(skin), MODEL.inverted()
    yield
    for i in range(start,len(skin)):
        p, n, c, joint = skin[i]
        x,y,z = inverse @ V(p)
        if above < z < below and abs(x) < width and y < depth:
            assert joint == kit.JOINTS.index("Head")
            skin[i] = p,n,c,"Jaw"


def speaking_mouth(path, radius, color, sides, hinge, eyes):
    """Keep the original smile. A ribbon and a rolled lower lip nest inside it at rest."""
    tube(path,radius,color,sides)
    jaw = dict(name="Jaw",parent="Head",hinge=xyz(MODEL @ V(hinge)),
               tail=xyz(MODEL @ V(path[1])),axis=[-1,0,0],max_angle_rad=radians(12),
               mask="JOINTS_0.y",eye_midpoint=xyz(MODEL @ V(eyes)))
    head = kit.JOINTS.index("Head")
    assert head == 5 and JOINT == "Head"
    # Keep the new corners at the end of the primitive, preserving all old indices.
    corners = BATCH[ACTOR][0]
    first = len(corners)
    rail = []
    for t in (-.86,-.60,-.34,0,.34,.60,.86):
        p = V(path[1]).lerp(V(path[0 if t < 0 else 2]),abs(t))
        rail.append(p + V((0,-1,-1.7 + .9*t*t)))
    with chin_band(path[1][2]+15, .73*abs(path[0][0]), -100):
        tube(rail,[.6,1.8,2.7,3.2,2.7,1.8,.6],"a24239",7)
    # The upper edge stays on Head. The ends close into triangles at the dimples.
    top, bottom = [], []
    for i,p in enumerate(rail):
        normal = tuple(V(((i-3)*.10,-1,0)).normalized())
        upper = tuple(MODEL @ (p + V((0,.7,2.2))))
        lower = tuple(MODEL @ p)
        top.append((upper,normal,(5,1,3),head))
        bottom.append((lower,normal,(18,2,5),"Jaw"))
    for i in range(len(rail)-1):
        if i:
            corners.extend((top[i],bottom[i],top[i+1]))
        if i < len(rail)-2:
            corners.extend((top[i+1],bottom[i] if i else top[i],bottom[i+1]))
    MOUTHS[ACTOR] = jaw,corners[first:]
    del corners[first:]


def cast_joint(joint):
    # Author-only Jaw is a rigid child of Head. Its second weight stays zero.
    return (5,1,0,0) if joint == "Jaw" else (joint,0,0,0)


def visage():
    with chin_band(1280,68,-42):
        lathe([(1257,84,86),(1298,114,122),(1366,148,151),(1414,151,145),
               (1485,143,134),(1524,104,121)],[FACE,BLUSH,"e68a58",BLUSH,FACE],24,.29)
    orb((0,62,1361),(164,136,157),SILVER,16)
    paired(face_side)
    fin([(0,-156,1327,18,18),(0,-168,1339,36,32),(0,-161,1360,25,31),
         (0,-134,1433,12,9)],[FACE,SUN,BLUSH],10,.38)
    speaking_mouth([(-39,-169,1290),(0,-174,1279),(39,-169,1290)],
                   [3,7,3],LIP,7,(0,-45,1312),(0,-148,1397))
    # Broad locks gather into a wind-swept tied braid.
    for i in range(-2,3):
        z = abs(i)*51
        with chin_band(1280,53,-80,1240) if i == 0 else local():
            fin([(i*18+10,-253,1034+z,2,2),(i*24,-253,1098+z,31,34),
                 (i*36,-211,1196+z*.44,43,43),(i*42,-148,1260,48,42),
                 (i*41,-118,1277-5*abs(i),31,24)], "d6ddce" if i%2 else MILK,9,.42)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            for i in range(2):
                feather([(26+i*48,-283+26*i,1090+55*i,1,1),
                         (38+i*45,-271+27*i,1152+i*34,18,14),
                         (49+i*32,-240+16*i,1228,23,20),
                         (51+i*41,-193,1278,4,3)],
                        (MILK,PEARL,SILVER,PEARL,MILK,PEARL))
    for s in SIGNS:
        tube([(9*s,-252,1222),(-12*s,-277,1174),(14*s,-293,1138),(-9*s,-286,1099),
              (8*s,-283,1077)],[7,10,14,12,8],PEARL if s<0 else IVORY,7)
    with local((0,-249,1070),(13,0,0)):
        lathe([(-30,32),(-23,37),(6,46),(12,44)],[GOLD,TEAL,BRASS],12)
        gem((0,-43,-10),13,18,8,GOLD)
    fin([(47,-290,969,2,2),(11,-274,1000,29,25),(0,-258,1049,26,29)],PEARL,9,.5)


def hat():
    # Woven ribs run between two raised bindings. The brim lifts over the eyes.
    def lift(k, a):
        return 1, (51*cos(a)+9*cos(3*a))*max(0,1-k*.105)
    rows = [(1452,178),(1456,349),(1468,404),(1483,408),(1493,397),(1505,361),
            (1512,350),(1526,328),(1550,292),(1574,253),(1597,215),(1618,179),
            (1644,145),(1653,142),(1697,106),(1722,63),(1732,32)]
    cols = [DEEP,UMBER,GOLD,EDGE,TEAL,GOLD,LINEN,SHADE,LINEN,SHADE,LINEN,
            IVORY,GOLD,TEAL,BRASS,GOLD]
    def weave(k, i):
        if 6<=k<=11:
            return [LINEN,"db9e50","fbc779","ecb05c"][(i+k*2)%4]
        return cols[k]
    lathe(rows,weave,64,.55,lift)
    for i in range(24):
        a = i*tau/24
        path = [(r*sin(a),-r*cos(a),z+lift(k,a)[1]+2) for k,(z,r) in enumerate(rows) if k in (6,9,12)]
        tube(path,[4,3,5],BRASS if i%3==0 else IVORY,5)
    for k in (7,9,11):
        z,r = rows[k]
        path = [(r*sin(a),-r*cos(a),z+lift(k,a)[1]+2) for a in (j*tau/48 for j in range(48))]
        tube(path,3,LINEN if k==9 else GOLD,5,loop=True)
    lathe([(1721,33),(1742,42),(1749,23),(1780,4)],[COPPER,EDGE,GOLD],12)
    jewel((0,-173,1653),46,64,angles=(-36,0,0))
    for s in SIGNS:
        pendant(s*345,-145,1464,57,15,AZURE)
    with local((194,10,1600),(0,0,10)):
        for i,col in enumerate((TEAL,SAGE,IVORY)):
            feather([(0,0,0,4,3),(46+i*10,8,27,23,11),(82+26*i,3,87-16*i,22,10),
                     (103+47*i,11,166-42*i,2,1)],(col,GOLD,col,col,LINEN,col))


def small_bell(at, size, angles=O):
    with local(at,angles,(size,)*3):
        lathe([(7,87),(0,106),(16,109),(28,95),(53,76),(121,62),(145,43),
               (154,19),(133,17),(106,43),(39,56)],
              [UMBER,GOLD,BRASS,EDGE,BRASS,GOLD,EDGE,UMBER,COPPER,UMBER,UMBER],14,.53,circuit=True)
        ring((0,0,158),21,7,GOLD,(90,0,0),12)
        ring((0,0,61),75,5,GOLD,n=14)
        tube([(0,0,127),(0,0,-12)],7,UMBER)
        orb((0,0,-20),(26,26,29),GOLD,8)
        gem((0,-69,95),17,25,11,FIRE)


def staff():
    x,y,z = GRIP["R"]
    with local((x+87,y,4),(0,-4.55,0),joint="HandR"):
        lathe([(5,13),(43,31),(112,20),(z-130,19),(z+135,21),(1274,24),
               (1334,41),(1370,32),(1396,57)],[BRASS,GOLD,UMBER,LEATHER,UMBER,BRASS,TEAL,GOLD],12)
        for h in (121,z-111,z-79,z+82,z+119,1240,1315):
            lathe([(h-8,20),(h,29),(h+11,26)],[GOLD,BRASS],10)
        tube([(0,0,1255),(-74,0,1323),(-172,0,1331),(-215,0,1298)],
             [23,21,17,9],[BRASS,GOLD,BRASS],8)
        ring((-192,0,1296),23,6,EDGE,(90,0,0),12)
        small_bell((-222,0,1139),.91,(0,14,0))
        lathe([(1373,24),(1411,74),(1422,91),(1452,96),(1554,82),(1571,102),
               (1580,104),(1634,49),(1644,22)],[GOLD,BRASS,FIRE,FIRE,GOLD,BRASS,TEAL,GOLD],8)
        for i in range(6):
            with local(angles=(0,0,i*60+30)):
                tube([(0,-70,1410),(0,-102,1452),(0,-91,1562),(0,-49,1633)],
                     [6,7,5,4],BRASS,6)
        ring((0,0,1647),39,9,EDGE,(90,0,0),16)
        gem((0,-102,1510),17,34,8,GOLD)
        gem((0,0,1649),13,18,11,FIRE)


def keeper():
    pose_keeper()
    paired(boot)
    robe()
    mantle()
    for side in "LR":
        arm(side)
    with local(joint="Head"):
        visage()
        hat()
    staff()


# The Shattered Bell. Angles vary along each fracture. A recessed strip of
# aether bridges the two lips, leaving a broken tooth on the bottom edge.
def broken_bell(p, scale, angles, crystal=False):
    with local(p,angles,scale):
        profile = [(0,287),(26,288),(48,259),(84,234),(121,224),(152,213),
                   (218,201),(284,189),(336,163),(373,123),(390,64)]
        paint = [GOLD,BRASS,UMBER,GOLD,BRASS,"j323473" if crystal else COPPER,
                 "j227da7" if crystal else BRASS,"j2b4184" if crystal else BRASS,GOLD,EDGE]
        cracks = [-.52, .31, 1.65, 2.71, 3.64, 4.93]
        jag = [-.04,-.01,.066,.055,.14,-.024,.095,-.044,.037,.018,0]
        for j, a in enumerate(cracks):
            b = cracks[j+1] if j+1<len(cracks) else cracks[0]+tau
            f = 1 if j%2 else -1
            arc, inset = [], []
            steps = round((b-a)*6)
            for k,(z,r) in enumerate(profile):
                lo, hi = a+f*jag[k], b-f*jag[k]
                def point(t,radius,level=z):
                    return (radius*sin(t),-radius*cos(t),level)
                row = [point(lo+.028+(hi-lo-.056)*i/steps,r) for i in range(steps+1)]
                arc.append(row)
                inset.append([point(lo-.017,r-7),point(lo+.017,r-7),point(lo,r-19)])
            grid(inset,AQUA,.61)
            # Fold the profile back along the inside wall of each shard.
            layers = arc + [[(x*(1-36/r),y*(1-36/r),z+(-7 if k else 9))
                             for x,y,z in arc[k]] for k,(_,r) in reversed(list(enumerate(profile)))]
            cols = paint+[UMBER]*(len(layers)-len(paint))
            grid(layers,cols,.67,wrap=False,circuit=True)
        lathe([(356,68),(399,75),(410,52)],[BRASS,GOLD],12)
        for i in range(8):
            with local(angles=(0,0,i*45)):
                with local((0,-213,211),(-11,0,0)):
                    jewel(O,31,71,AQUA if i%2==0 else ICE)
                    for s in SIGNS:
                        tube([(s*17,-2,-59),(s*48,1,-9),(s*48,1,29),
                              (s*70,7,57)], [3,6,5,2],GOLD if i%2 else AQUA,5)


def echo_bell():
    broken_bell((0,0,670),(1.04,.97,1.05),O,True)
    ring((0,0,1156),76,18,GOLD,(90,0,0),20)
    ring((0,0,1156),52,6,AQUA,(90,0,0),16)
    gem((0,0,1151),21,36,19,ICE)
    # A spirit peers out through the dark sound bow.
    orb((0,-26,677),(215,194,163),ONYX,16)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            feather([(25,-228,586,2,1),(70,-223,609,34,16),(122,-197,645,43,14),
                     (165,-170,663,3,2)],AQUA)
            feather([(11,-274,588,2,2),(67,-263,650,51,25),(173,-195,715,51,26),
                     (234,-94,840,4,3)],(GOLD,EDGE,UMBER,COPPER,EDGE,BRASS))
            with local((205,10,785),(0,17,0)):
                feather([(0,0,-229,2,2),(44,0,-95,66,55),(45,0,20,110,68),
                         (110,0,117,65,41),(126,0,286,2,2)],(AZURE,ICE,SEA,SEA,GOLD,SEA))
                feather([(38,-41,-50,3,2),(82,-61,32,48,20),(160,-22,127,4,2)],
                        (ICE,EDGE,BLUE,SEA,GOLD,AZURE))
            pendant(286,0,704,104,28,AQUA)
    for i in range(8):
        with local(angles=(0,0,i*45+22.5)):
            feather([(0,-211,831,2,2),(0,-204,912,40,22),
                     (0,-176,1003,23,14),(0,-135,1055,2,2)],FROST)
    for i in range(22):
        with local(angles=(0,0,i*360/22)):
            gem((0,-277,689),10,11,26,EDGE)
    jewel((0,-285,708),57,103)
    gem((0,-216,550),19,27,12,GOLD)


def current():
    gem((0,0,395),151,240,143,(AQUA,ICE,AZURE,SEA))
    for j in range(3):
        with local(angles=(0,0,120*j)):
            path = []
            for i,(z,r,w) in enumerate([(112,18,2),(198,74,28),(249,142,40),(344,151,46),
                                        (406,157,48),(489,189,28),(567,176,2)]):
                a = i*.79
                path.append((r*sin(a),-r*cos(a),z,w,w*.69))
            curve = []
            for a,b in zip(path,path[1:]):
                curve.extend([a,tuple((x+y)*.5 for x,y in zip(a,b))])
            fin(curve+[path[-1]], [c for c in [ICE,AZURE,SEA,"j354199",AZURE,AQUA] for _ in range(2)],8,.48)
    gem((0,0,158),32,79,31,AQUA)


def orbit(tilt, radius, count, opposite):
    with local((0,0,529),(12,tilt,0)):
        for i in range(count):
            angle = i*360/count
            ring(O,radius,11 if opposite else 16,GOLD,n=10,start=angle+11,span=360/count-22)
            ring(O,radius-25,4,AZURE if opposite else EDGE,n=8,start=angle+18,span=360/count-36)
            with local(angles=(0,0,angle)):
                jewel((0,-radius,0),28 if opposite else 37,59 if opposite else 79,AQUA if i%2 else ICE)
                for s in SIGNS:
                    gem((s*39,-radius,0),9,15,10,EDGE)


def echo():
    with local(actor=SHELL):
        echo_bell()
    with local(actor=VORTEX):
        current()
    with local(actor=ORBIT):
        orbit(22,505,5,False)
    with local(actor=COUNTER):
        orbit(-31,442,4,True)


# Archon of Stillness. The sunburst, belfry and twin bells repeat the
# Elder's motifs with knife edges, interrupted arcs and a cold light.
GILT = (GOLD,EDGE,UMBER,COPPER,BRASS,BRASS)
ARMOR = (STEEL,GOLD,ONYX,ONYX,BRASS,SLATE)
FROST = (ICE,RAY,BLUE,SEA,GOLD,AZURE)


def archon_head():
    lathe([(2020,125,109),(2206,202,176),(2350,221,198),(2499,164,162)],
          [STEEL,ONYX,ONYX],16)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            for i in range(3):
                x = 68+i*22
                y = -214+i*10
                z = 2077+i*72
                feather([(x-57,y,z,4,3),(x,y,z+47,42,19),
                         (x+83,y+60,z+120,16,13),(x+111,y+131,z+170,2,2)],
                        ARMOR if i<2 else GILT)
            feather([(18,-214,2247,2,2),(75,-207,2260,44,14),
                     (135,-182,2294,41,12),(185,-142,2335,3,3)],AQUA)
            feather([(26,-218,2182,3,3),(77,-204,2198,41,13),(147,-165,2243,4,3)],AZURE)
            feather([(175,-48,2108,3,3),(218,-53,2282,52,84),
                     (269,-21,2411,57,59),(329,16,2677,2,3)],GILT)
            feather([(218,-124,2248,2,2),(245,-122,2354,24,17),(303,-40,2568,3,2)],FROST)
    feather([(0,-254,2037,2,1),(0,-238,2158,35,31),(0,-236,2331,44,35),
             (0,-223,2386,3,2)],GILT)
    broken_bell((0,0,2347),(.965,.92,.89),O)
    jewel((0,-260,2404),78,135,AQUA,(-18,0,0))
    ring((0,0,2758),71,21,BRASS,(90,0,0),18)
    gem((0,-4,2762),28,52,31,AQUA)
    for i in range(6):
        with local(angles=(0,0,30+i*60)):
            feather([(0,-178,2509,5,4),(0,-174,2577,44,37),
                     (0,-179,2681,23,26),(0,-212,2794,3,3)],GILT)


def carapace():
    lathe([(1053,285,204),(1262,232,185),(1479,211,175),(1794,404,226),
           (1979,494,244),(2057,374,223),(2136,161,142)], [STEEL,ONYX,STEEL,ONYX,SLATE,BRASS],16)
    for i in range(3):
        with local((0,0,1290+i*114)):
            w = 257+i*21
            lathe([(0,w,198),(19,w+7,205),(123,w-15,182)], [BRASS,STEEL],16,.58,
                  lambda k,a:(1,-78*cos(2*a)))
    lathe([(1091,335,262),(1133,349,266),(1206,315,244),(1234,307,244)],
          [BRASS,UMBER,GOLD],16)
    jewel((0,-281,1160),96,134)
    # Rib vault on both sides, a faceted pendulum suspended inside.
    for sign in SIGNS:
        with local(scale=(sign,1,1)):
            feather([(5,-263,1269,4,3),(114,-262,1427,62,55),
                     (247,-229,1660,113,84),(309,-209,1850,148,72),
                     (308,-123,1971,143,64),(226,-64,2052,4,4)],ARMOR)
            feather([(22,-302,1405,3,3),(167,-316,1634,41,33),
                     (227,-307,1817,34,34),(193,-271,1942,46,20),
                     (334,-191,2112,4,2)],GILT)
            for i in range(3):
                z, x = 1490+i*129, 178+i*55
                feather([(x,-312,z,2,1),(x+82,-302,z+112,76,45),
                         (x+178,-215,z+235,39,26),(x+194,-178,z+327,3,2)],ARMOR)
            feather([(18,-321,1904,2,3),(138,-314,1980,91,55),
                     (323,-201,2055,77,52),(451,-111,2156,3,3)],GILT)
            with local((0,0,0),(0,0,180)):
                feather([(44,-245,1249,5,4),(163,-229,1548,72,48),
                         (268,-198,1818,159,61),(399,-95,2011,16,13)],ARMOR)
    gem((0,-264,1713),174,281,103,(AZURE,ICE,RAY,SEA))
    gem((0,-367,1713),62,163,32,AQUA)
    jewel((0,-336,1992),64,93,ICE)
    with local((0,0,0),(0,0,180)):
        jewel((0,-241,1751),135,262)
        for i in range(4):
            gem((0,-264,1566-i*84),36,60,26,BRASS)


def halo():
    with local((0,365,2087),(90,0,0),(1.136,1,1)):
        for i in range(12):
            with local(angles=(0,0,i*30)):
                for r,t,c in [(635,30,BRASS),(686,14,EDGE),(576,13,AQUA)]:
                    ring(O,r,t,c,n=5,start=4,span=22)
                with local((0,-625,0),(90,0,0)):
                    jewel(O,38,86,AQUA)
                    gem((0,0,99),15,31,16,GOLD)
                with local(angles=(0,0,15)):
                    gem((0,-637,0),14,37,44,EDGE)
    for s in SIGNS:
        for i in range(3):
            x = s*(614-i*108)
            z = 1890-i*101
            tube([(x,363,z),(x,363,z-341)],8,BRASS)
            with local((x,363,z-300)):
                lathe([(-162,34),(-128,26),(58,29),(74,34)], [GOLD,BRASS,GOLD],8)
                gem((0,0,-211),26,50,24,AQUA)


def skirt():
    for s in SIGNS:
        with local(scale=(s,1,1)):
            # Flared coat tails, separate tassets and a forked processional banner.
            for j in range(3):
                with local(angles=(0,0,83+j*37)):
                    path = [(0,-574+j*52,115+j*45,5,5),(0,-535+j*53,242+j*44,166,43),
                            (0,-392+j*35,736,184,61),(0,-261+j*31,1146-j*13,73,71)]
                    feather(path,(TEAL,GOLD,PLUM,PLUM,GOLD,DEEP))
                    jewel((0,-555+j*52,318+j*42),33,78,ICE)
            for i in range(2):
                with local((283,-117,862+i*125),(0,-19,42)):
                    feather([(0,-74,-186,4,3),(0,-63,-65,156,64),
                             (0,-12,112,148,78),(0,0,184,97,46)], ARMOR)
                    feather([(0,-108,-140,3,2),(0,-132,-44,27,17),(0,-85,91,5,2)],GILT)
            with local((0,0,0),(0,0,3)):
                feather([(78,-381,292,3,3),(90,-369,443,77,31),
                         (72,-315,914,65,41),(62,-265,1132,59,25)],
                        (TEAL,GOLD,DEEP,DEEP,BRASS,TEAL))
                for i in range(3):
                    gem((80,-408+13*i,461+104*i),31,71,16,GOLD if i!=1 else AQUA)


def leg(s):
    shaft((164,0,1130),(307,-55,647),[(0,152),(.65,158),(.96,121)],ONYX,12)
    orb((305,-57,616),(135,135,138),UMBER,12)
    shaft((307,-55,617),(365,0,144),[(0,125),(.17,161),(.26,154),(.78,107),(1,134)],
          [BRASS,STEEL,STEEL,GOLD],12)
    with local((360,-9,0),(0,0,13)):
        lathe([(0,86,199,0,-58),(43,163,228,0,-69),(62,160,222,0,-68),
               (147,149,193,0,-40),(198,122,128)], [ONYX,BRASS,STEEL,SLATE],12)
        for j in range(3):
            with local(((j-1)*95,-226+abs(j-1)*23,0)):
                feather([(0,-95,12,23,22),(0,-48,53,52,55),
                         (0,-15,129,46,68),(0,54,170,22,18)],GILT)
        feather([(0,-192,112,5,3),(-17,-145,263,112,58),
                 (-41,-158,470,131,56),(-45,-109,568,84,38)],ARMOR)
        feather([(0,-234,139,3,3),(-19,-201,312,28,21),(-44,-216,532,5,3)],GILT)
        feather([(-41,-229,401,4,3),(-56,-215,565,129,71),
                 (-56,-191,675,123,62),(-55,-114,793,3,2)],GILT)
        for sign in SIGNS:
            tube([(-11,-220,231),(-35+sign*64,-197,331),(-41+sign*81,-196,448)],
                 [4,8,3],GOLD,5)
        jewel((-54,-282,596),52,96,AQUA)


def gauntlet(s):
    a = (502,-4,1867)
    b = (712,15,1449)
    c = (936,-330,1304) if s<0 else (757,-163,1042)
    shaft(a,b,[(0,129),(.61,106),(.75,122),(.82,113),(1,77)], [STEEL,ONYX,BRASS,STEEL],12)
    orb(b,(118,116,124),BRASS)
    with local(c,V((0,0,1)).rotation_difference((V(b)-V(c)).normalized())):
        lathe([(24,133),(62,150),(85,126),(257,124),(328,149),(350,143)],
              [GOLD,BRASS,STEEL,SLATE,BRASS],12)
        for j in range(5):
            with local(angles=(0,0,72*j)):
                tube([(29,-138,105),(66,-116,161),(62,-118,205),
                      (29,-140,252)], [3,6,6,3],GOLD,5)
                feather([(0,-126,67,4,3),(0,-135,138,55,26),(0,-173,386,3,2)],ARMOR)
                gem((0,-160,157),13,43,9,AQUA)
    with local(c):
        orb((0,-30,-44),(117,106,108),ONYX)
        for j in range(4):
            if s<0:
                z = 17-j*49
                tube([(76+j*2,-57,z-8),(67,-116,z+j*2),(25,-141,z-2),(-47,-144,z),(-74,-88,z)],
                     [32,34,29,25,11],[STEEL,BRASS,GOLD,EDGE],7)
            else:
                x = j*52-69
                tube([(x,-72,-59-j*6),(x,-85,-147),(x-11,-104,-200),(x-43,-128,-249+j*13)],
                     [34,30,24,3],[STEEL,BRASS,EDGE],7)
        tube([(-81,-57,1),(-118,-112,-47),(-113,-146,-102),(-89,-171,-125)],
             [44,41,31,5],[STEEL,BRASS,EDGE],8)


def pauldron(s):
    with local((595,-4,1821),(3,-19,0)):
        broken_bell(O,(1.05,1,1.03),O)
        lathe([(-73,186),(-46,209),(-12,229),(49,196)],[GOLD,SLATE,ONYX],14)
        ring((0,0,453),67,17,GOLD,(90,0,0),14)
        for i in range(2):
            x = 117+i*82
            feather([(x,-33,122-i*43,5,5),(x+39,-16,247-i*42,63,61),
                     (x+121,15,409-i*63,39,33),(x+137,32,570-i*73,3,3)],ARMOR)
        jewel((0,-284,44),60,99,AQUA)
        pendant(265,-44,4,106,31,AZURE)


def halberd():
    # A fork holds two independently hung chimes inside the crescent blades.
    with local((-936,-397,1260),(0,-15,0)):
        lathe([(-1302,6),(-1167,54),(-1093,33),(-294,34),(-272,49),
               (-193,36),(164,35),(213,51),(235,34),(861,37),(926,69)],
              [GOLD,BRASS,STEEL,GOLD,BRASS,LEATHER,BRASS,EDGE,STEEL,BRASS],12)
        for z in (-1060,-321,287,802,863):
            lathe([(z,38),(z+18,49),(z+36,39)],[BRASS,GOLD],10)
        feather([(0,0,798,5,3),(0,0,1063,89,82),(0,0,1207,114,59),
                 (0,0,1520,4,3)],GILT)
        feather([(0,-70,969,4,3),(0,-74,1128,51,21),(0,-21,1418,2,1)],FROST)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                path = [(335,0,586,3,3),(262,0,762,69,32),(234,0,928,84,46),
                        (250,0,1106,81,39),(303,0,1282,46,26),(347,0,1401,3,2)]
                feather(path,(STEEL,EDGE,BRASS,BRASS,GOLD,SLATE))
                tube([(x+w*.82,-d*.37,z) for x,y,z,w,d in path],
                     [3,12,12,12,9,2],ICE,6)
                feather([(25,0,1017,5,4),(109,0,1081,126,56),
                         (212,0,1186,105,43),(318,0,1302,4,2)],GILT)
                tube([(32,0,783),(144,0,720),(233,0,787)],[17,11,24],GOLD)
                tube([(108,0,1079),(108,0,945)],7,GOLD)
                small_bell((110,0,857),.52)
                jewel((258,-44,970),44,92,AQUA)
        jewel((0,-69,1042),87,139,AQUA)


def archon():
    with local(actor=BOSS):
        halo()
        paired(leg)
        skirt()
        carapace()
        paired(gauntlet)
        paired(pauldron)
        archon_head()
        halberd()


# glTF uses +Y for height. Turn about vertical so the front points down -Z.
def basis(p):
    return [-p[0],p[2],p[1]]


def xyz(p):
    return [v*.001 for v in basis(p)]


def quat(q):
    return [-q.x,q.z,q.y,q.w]


def material(finish):
    name, metal, rough, emit = finish
    result = dict(name=name,pbrMetallicRoughness=dict(metallicFactor=metal,roughnessFactor=rough))
    if emit:
        result["emissiveFactor"] = emit
    return result


class Pack:
    def __init__(self):
        self.binary = bytearray()
        self.nodes = []
        self.doc = dict(asset=dict(version="2.0",generator="Solvane / Blender "+bpy.app.version_string),
                        accessors=[], bufferViews=[], nodes=self.nodes, meshes=[],
                        materials=list(map(material,SURFACES)))
        self.clip = dict(name="HollowEcho_Resonance",channels=[],samplers=[])

    def accessor(self, data, kind, component=5126, normalized=False, bounds=False):
        data = np.asarray(data, dtype={5121:"u1",5123:"<u2",5126:"<f4"}[component])
        views, accs = self.doc["bufferViews"], self.doc["accessors"]
        acc = dict(bufferView=len(views),componentType=component,count=len(data),type=kind)
        if bounds:
            acc.update(min=np.atleast_1d(data.min(0)).tolist(),max=np.atleast_1d(data.max(0)).tolist())
        if normalized:
            acc["normalized"] = True
        views.append(dict(buffer=0,byteOffset=len(self.binary),byteLength=data.nbytes))
        self.binary.extend(data.tobytes())
        self.binary.extend(bytes(-len(self.binary)%4))
        accs.append(acc)
        return len(accs)-1

    def node(self, name, parent=None, **fields):
        i = len(self.nodes)
        if parent is not None:
            self.nodes[parent].setdefault("children",[]).append(i)
        self.nodes.append(dict(name=name,**fields))
        return i

    def rig(self, parent):
        keys, inv = {}, []
        for key, base, _ in kit.BIND:
            rot = TURN.get(base,Quaternion()).inverted() @ TURN[key]
            offset = REST[key]-REST.get(base,V())
            keys[key] = self.node(key,keys.get(base,parent),translation=xyz(offset),rotation=quat(rot))
            mat = Matrix.LocRotScale(V(xyz(PIVOT[key])),self.world_rotation(key), V((1,1,1)))
            inv.append([v for row in mat.inverted().transposed() for v in row])
        for name,(joint,offset,angles) in kit.SOCKETS.items():
            self.node(name,keys[joint],translation=xyz(offset),rotation=quat(kit.rotation(*angles)))
        self.doc["skins"] = [dict(name=kit.REVISION, skeleton=keys["Root"],joints=list(keys.values()),
                                  inverseBindMatrices=self.accessor(inv,"MAT4"))]

    @staticmethod
    def world_rotation(key):
        q = TURN[key]
        return Quaternion([q.w,-q.x,q.z,q.y])

    def mesh(self, name, node, pivot=O):
        primitives = []
        for mat, corners in sorted(BATCH[name].items()):
            if name in MOUTHS and mat == 0:
                corners = corners + MOUTHS[name][1]
            vertices = {}
            indices = [vertices.setdefault(k,len(vertices)) for k in corners]
            assert len(vertices)<65536
            positions = [xyz(V(p)-V(pivot)) for p,_,_,_ in vertices]
            attrs = dict(POSITION=self.accessor(positions,"VEC3",bounds=True),
                         NORMAL=self.accessor([basis(n) for _,n,_,_ in vertices],"VEC3"),
                         COLOR_0=self.accessor([(*c,255) for _,_,c,_ in vertices],"VEC4",5121,True))
            if name in MOUTHS:
                attrs["JOINTS_0"] = self.accessor([cast_joint(j) for _,_,_,j in vertices],"VEC4",5121)
                attrs["WEIGHTS_0"] = self.accessor([(255,0,0,0)]*len(vertices),"VEC4",5121,True)
            prim = dict(attributes=attrs,indices=self.accessor(indices,"SCALAR",5123),material=mat)
            primitives.append(prim)
        self.nodes[node]["mesh"] = len(self.doc["meshes"])
        self.doc["meshes"].append(dict(name=name,primitives=primitives))

    def channel(self, node, path, values):
        times = np.linspace(0,8,len(values))
        self.clip["channels"].append(dict(sampler=len(self.clip["samplers"]),target=dict(node=node,path=path)))
        self.clip["samplers"].append(dict(input=self.accessor(times,"SCALAR",bounds=True),
                                         output=self.accessor(values,"VEC3" if path=="translation" else "VEC4")))

    def floating(self, root):
        pivot = (0,0,529)
        beat = [tau*i/48 for i in range(49)]
        bell = self.node(SHELL,root)
        self.mesh(SHELL,bell)
        self.channel(bell,"translation",[[0,.026*sin(2*t),0] for t in beat])
        for name, tilt, direction in [(VORTEX,0,1),(ORBIT,22,1),(COUNTER,-31,-1)]:
            obj = self.node(name,bell,translation=xyz(pivot))
            self.mesh(name,obj,pivot)
            axis = V((0,0,1))
            if tilt:
                axis = Euler((radians(12),radians(tilt),0)).to_matrix() @ axis
            # Keep quaternion signs continuous at the half turn.
            values = [[*basis(axis*(sin(t/2)*direction)),cos(t/2)] for t in beat]
            self.channel(obj,"rotation",values)

    def export(self):
        mentor = self.node(ELDER,extras=dict(jaw=MOUTHS[ELDER][0]))
        self.rig(mentor)
        self.mesh(ELDER,self.node("Keeper_Sunweave",mentor,skin=0))
        wisp = self.node(ECHO)
        self.floating(wisp)
        archon = self.node(BOSS)
        self.mesh(BOSS,archon)
        self.doc.update(scene=0,scenes=[dict(name="Dawnbreak Isle",nodes=[mentor,wisp,archon])],
                        buffers=[dict(byteLength=len(self.binary))],animations=[self.clip])
        doc = json.dumps(self.doc,separators=(",",":")).encode()
        doc += b" "*(-len(doc)%4)
        size = 28+len(doc)+len(self.binary)
        assert size <= 2.2*1024**2
        GLB.write_bytes(struct.pack("<4sIII4s",b"glTF",2,size,len(doc),b"JSON")+doc+
                        struct.pack("<I4s",len(self.binary),b"BIN\0")+self.binary)
        print("GLB",size,"bytes")


def verify_export(path=GLB, actors=(ELDER,)):
    # Scan every subtree together, including cross-actor contacts at the origin.
    sys.path.insert(0,str(HERE.parents[1] / "tooling"))
    import check_coplanar
    assert tuple(rig[0] for rig in packed_jaws(path)) == actors
    triangles = check_coplanar.parse_glb_triangles(path)
    findings = check_coplanar.scan_triangles(triangles)
    counts = defaultdict(int)
    for name,_,_,_ in triangles:
        actor = {"Keeper_Sunweave":ELDER,BOSS:BOSS}.get(name,ECHO) if path == GLB else name
        counts[actor] += 1
    if path == GLB:
        assert set(counts) == {ELDER,ECHO,BOSS}
    print("Triangles",dict(counts))
    print("Coplanar overlapping triangle pairs",sum(len(v) for v in findings.values()))
    assert not findings and counts


def main():
    if "--lipsync" in sys.argv:
        lipsync_preview("--draft" in sys.argv)
        return
    keeper()
    echo()
    archon()
    Pack().export()
    verify_export()
    if "--mesh" not in sys.argv:
        showcase("--draft" in sys.argv)



# Cycles turntable and illuminated folio. All render passes reuse the plate
# destination. Decorations are generated in memory and never enter the GLB.
GILD = (239,188,106)
PALE = (255,234,198)
HAIRLINE = (133,108,71)
SEAFOAM = (119,213,201)
NAMES = ["Elder Bellkeeper","Hollow Echo","Bell-Archon"]
LABELS = ["SANCTUARY KEEPER","RESONANCE RING","SENTINEL OF STILLNESS"]
SIZES = ["1.78 m","1.25 m","2.85 m"]
HEIGHTS = [1.78,1.25,2.85]


def link(data):
    obj = bpy.data.objects.new(data.name,data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def studio(draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(GLB))
    scene = bpy.context.scene
    scene.frame_set(0)
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.color = (.34,.44,.68)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4 if draft else 24
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    if sys.platform=="darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type=="METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.film_transparent = True
    scene.render.use_persistent_data = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(PLATE)
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.camera = link(bpy.data.cameras.new("Portrait"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.sensor_fit = "HORIZONTAL"
    for mat in bpy.data.materials:
        if mat.name in ("Aether","Lantern"):
            mat.node_tree.nodes.get("Principled BSDF").inputs["Emission Strength"].default_value = 3.8
    for pos,power,tint,extent in [
            ((4,4,5.5),618,(1,.78,.51),3.7),((-4,3,3),390,(.48,.76,1),3.0),
            ((-2,-3,4),841,(1,.75,.41),2.2),((3,-3,3),725,(.49,.91,1),2.4),
            ((0,4,.9),115,(1,.80,.61),3.1)]:
        lamp = link(bpy.data.lights.new("Softbox","AREA"))
        lamp.location = V(pos)
        lamp.rotation_euler = (lamp.location-V((0,0,1.32))).to_track_quat("Z","Y").to_euler()
        lamp.data.energy,lamp.data.color,lamp.data.size = power,tint,extent
    return scene


def photograph(scene, i, w, h, back):
    root = bpy.data.objects[(ELDER,ECHO,BOSS)[i]]
    points = []
    deps = bpy.context.evaluated_depsgraph_get()
    for obj in scene.objects:
        if obj.type!="MESH":
            continue
        obj.hide_render = obj!=root and obj not in root.children_recursive
        if not obj.hide_render:
            mesh = obj.evaluated_get(deps).data
            points.extend([obj.matrix_world @ v.co for v in mesh.vertices])
    cam = scene.camera
    angle = radians(([144,141,145] if back else [-6,0,3])[i])
    direction = V((sin(angle),cos(angle),.19 if back else [.056,.103,.08][i])).normalized()
    orient = direction.to_track_quat("Z","Y")
    cam.rotation_euler = orient.to_euler()
    proj = np.array([orient.inverted() @ v for v in points])
    lo,hi = proj.min(axis=0),proj.max(axis=0)
    focus = orient @ V(.5*(lo+hi))
    cam.location = focus+direction*15
    cam.data.ortho_scale = float(max((hi[0]-lo[0])/.96,(hi[1]-lo[1])*w/h/.956))
    scene.render.resolution_x,scene.render.resolution_y = w,h
    bpy.ops.render.render(write_still=True)
    src = oiio.ImageInput.open(str(PLATE))
    rgba = src.read_image(format=oiio.FLOAT)
    src.close()
    return rgba, w/cam.data.ortho_scale


def inscription(page,k,x,y,title,size,color=PALE,serif=True,space=0):
    path = "/System/Library/Fonts/Supplemental/"+("Georgia.ttf" if serif else "DIN Alternate Bold.ttf")
    font = blf.load(path) if Path(path).exists() else 0
    blf.size(font,size*k)
    lines = list(title) if space else [title]
    advances = [blf.dimensions(font,j)[0]+space*k for j in lines]
    w,h = int(sum(advances)+size*k),int(2*size*k)
    buffer = imbuf.new((w,h))
    pen = (w-sum(advances)+space*k)/2
    with blf.bind_imbuf(font,buffer):
        blf.color(font,1,1,1,1)
        for part,width in zip(lines,advances):
            blf.position(font,round(pen),int(.65*size*k),0)
            blf.draw_buffer(font,part)
            pen += width
    with buffer.with_buffer() as data:
        mask = np.array(data)[::-1,:,3:4].astype("f")/255
    a,b = int(x*k)-w//2,int(y*k)-h//2
    patch = page[b:b+h,a:a+w]
    patch[:] = patch*(1-mask)+np.array(color)*mask


def star(page,k,x,y,w,h,color=GILD):
    x,y = int(k*x),int(k*y)
    for dy in range(-int(h*k),int(h*k)+1):
        radius = round(w*k*(1-abs(dy)/(h*k))**2)
        page[y+dy,x-radius:x+radius+1] = color


def rule(page,k,x1,x2,y,col=HAIRLINE):
    page[int(y*k):int(y*k)+max(1,k//2),int(x1*k):int(x2*k)] = col


def panel(page,k,x0,w,i):
    patch = page[99*k:805*k,x0*k:(x0+w)*k]
    gy,gx = np.ogrid[0:706*k,0:w*k]
    x = gx.astype("f")/k-w/2
    y = gy.astype("f")/k
    edge = w/2-9
    arch = np.sqrt(x*x+np.minimum((y-9)*1.87-edge,0)**2)
    glow = np.exp(-2.2*(x/w)**2-3*((y-320)/600)**2)
    base = np.array([[8,26,34],[12,21,42],[18,20,36]][i])
    light = np.array([[29,112,112],[55,78,143],[139,70,53]][i])
    tint = base+(light-base)*glow[:,:,None]
    opacity = np.clip((706-y)/90,0,1)*np.clip(edge-arch,0,1)
    patch[:] = patch*(1-opacity[:,:,None])+tint*opacity[:,:,None]
    for distance,c in [(0,GILD),(6,HAIRLINE)]:
        line = np.clip((.78-np.abs(arch-edge+distance))*k+.5,0,1)[:,:,None]
        patch[:] = patch*(1-line)+line*np.array(c)
    for j in range(-9,10):
        a = j*pi/20
        px,py = x0+w/2+(edge-6)*sin(a),108+(edge-(edge-6)*cos(a))/1.87
        if j==0:
            star(page,k,px,py,12,16)
            star(page,k,px,py,6,9,(12,32,41))
        else:
            star(page,k,px,py,2 if j%3 else 4,4 if j%3 else 8)
    for j in range(22):
        px = x0+w*(.09+.82*((j*.618+i*.3)%1))
        py = 322+(j*123.7)%393
        star(page,k,px,py,1+j%3,2+j%5,(166,135,90))
    # Engraved base, elliptical contact shadow and fine horizon.
    r = np.sqrt((x/(w*.42))**2+((y-662)/22)**2)
    for bound,color in [(1.04,HAIRLINE),(1,(14,33,40)),(.91,GILD),(.885,(35,61,64))]:
        cover = np.clip((bound-r)*22*k+.5,0,1)[:,:,None]
        patch[:] = patch*(1-cover)+cover*np.array(color)
    patch[:] = patch*(1-.83*np.exp(-r*r*3))[:,:,None]


def halation(rgb, k):
    """Diffuse only the hot gold and cold cyan highlights in the studio exposure."""
    r,g,b = rgb.transpose(2,0,1)
    warm = np.clip((r-.926)*15,0,1)*np.clip((g-.75)*5,0,1)*np.clip((r-b)*4,0,1)
    cold = np.clip((b-.926)*15,0,1)*np.clip((g-.77)*6,0,1)*np.clip((b-r)*4,0,1)
    glow = warm[:,:,None]*np.array([49,25,6],"f")+cold[:,:,None]*np.array([6,36,51],"f")
    for radius in (5*k,9*k,12*k):
        for axis in (0,1):
            values = np.swapaxes(glow,0,axis)
            pad = np.pad(values,((radius+1,radius),(0,0),(0,0)))
            acc = np.cumsum(pad,axis=0)
            span = radius*2+1
            glow = np.swapaxes((acc[span:]-acc[:-span])/span,0,axis)
    return glow


def composite(page,k,x,y,rgba,ppm,back):
    h,w = rgba.shape[:2]
    a,b = round(k*x-w/2),round(k*y-h/2)
    patch = page[b:b+h,a:a+w]
    exposure = rgba[:,:,:3]*255+patch*(1-rgba[:,:,3:4])
    if not back:
        exposure += halation(rgba[:,:,:3],k)
    patch[:] = np.clip(exposure,0,255)
    if back:
        return
    # Draw the same front silhouette again on a common metre grid.
    pixels = 83*k/ppm
    tw,th = int(w*pixels),int(h*pixels)
    coverage = rgba[np.arange(th*4)[:,None]*h//(th*4),np.arange(tw*4)*w//(tw*4),3]
    return coverage.reshape(th,4,tw,4).mean((1,3))[:,:,None]


def comparison(page,k,profiles):
    left,right,ground = 1229,1757,1215
    inscription(page,k,1493,939,"HEIGHT  /  METRES",17,GILD,False,4)
    for j in range(7):
        y = ground-j*41.5
        rule(page,k,left,right,y,HAIRLINE if j%2==0 else (42,68,70))
        if j%2==0:
            inscription(page,k,left-20,y,str(j//2),16,GILD,False)
    for i,mask in enumerate(profiles):
        h,w = mask.shape[:2]
        x = [1304,1443,1627][i]*k-w//2
        y = ground*k-round(HEIGHTS[i]*83*k)-np.argmax(mask.max((1,2))>.2)
        box = page[y:y+h,x:x+w]
        box[:] = box*(1-mask)+np.array([GILD,SEAFOAM,PALE][i])*mask


def showcase(draft):
    scene = studio(draft)
    k = 1 if draft else 2
    page = np.full((1260*k,1800*k,3),(6,24,32),np.uint8)
    inscription(page,k,900,52,"Dawnbreak Isle",52)
    inscription(page,k,173,50,"S O L V A N E",21,GILD,False,4)
    inscription(page,k,1547,50,"ACT I   /   THE BROKEN CHORUS",17,GILD,False,3)
    for x1,x2 in [(320,676),(1124,1321)]:
        rule(page,k,x1,x2,50)
        star(page,k,x1,50,5,9)
        star(page,k,x2,50,5,9)
    profiles = []
    for i,(x,w) in enumerate([(16,552),(576,530),(1114,670)]):
        panel(page,k,x,w,i)
        mid = x+w//2
        front,ppm = photograph(scene,i,(w-30)*k,650*k,False)
        profiles.append(composite(page,k,mid,448 if i!=1 else 435,front,ppm,False))
        inscription(page,k,mid,819,NAMES[i],38)
        inscription(page,k,mid,862,LABELS[i]+"    /    "+SIZES[i],16,GILD,False,2)
    for x in [572,1110]:
        star(page,k,x,820,5,11)
    rule(page,k,39,1761,899)
    for x in [39,1761]:
        star(page,k,x,899,5,8)
    inscription(page,k,583,939,"TURNAROUND   /   REAR THREE-QUARTER",17,GILD,False,4)
    for i,x in enumerate([202,553,947]):
        rear,ppm = photograph(scene,i,[315,280,381][i]*k,289*k,True)
        composite(page,k,x,1102,rear,ppm,True)
    page[925*k:1224*k,1160*k:1160*k+max(1,k//2)] = HAIRLINE
    comparison(page,k,profiles)
    dst = oiio.ImageOutput.create(str(PLATE))
    dst.open(str(PLATE),oiio.ImageSpec(page.shape[1],page.shape[0],3,oiio.UINT8))
    dst.write_image(page)
    dst.close()
    print("Showcase",page.shape)


def packed_jaws(path):
    """Recover the zero-weight bit directly. Skin importers may discard that lane."""
    data = path.read_bytes()
    size = struct.unpack_from("<I",data,12)[0]
    doc = json.loads(data[20:20+size])

    def stream(pid, name):
        accessor = doc["accessors"][pid["attributes"][name]]
        view = doc["bufferViews"][accessor["bufferView"]]
        offset = 28+size+view["byteOffset"]
        width = 3 if accessor["type"]=="VEC3" else 4
        dtype = {5121:"u1",5126:"<f4"}[accessor["componentType"]]
        return np.frombuffer(data,dtype,accessor["count"]*width,offset).reshape(-1,width)

    for skin in doc["skins"]:
        assert tuple(doc["nodes"][i]["name"] for i in skin["joints"]) == kit.JOINTS
    for root in doc["scenes"][0]["nodes"]:
        actor = doc["nodes"][root]
        if not actor["name"].startswith("NPC_"):
            continue
        jaw = actor["extras"]["jaw"]
        child, = [doc["nodes"][i] for i in actor["children"] if "skin" in doc["nodes"][i]]
        mesh = doc["meshes"][child["mesh"]]
        assert mesh["name"] == actor["name"] and jaw["mask"] == "JOINTS_0.y"
        assert jaw["axis"] == [-1,0,0] and jaw["max_angle_rad"] == radians(12)

        def assembled(name):
            return np.concatenate([stream(p,name) for p in mesh["primitives"]])

        ids = assembled("JOINTS_0")
        moving = ids[:,1] == 1
        assert moving.any() and (ids[moving,0] == 5).all()
        assert (ids[:,0] < 24).all() and (ids[:,1] <= 1).all() and not ids[:,2:].any()
        assert (assembled("WEIGHTS_0") == [255,0,0,0]).all()
        print(mesh["name"],moving.sum(),"Jaw vertices",jaw["hinge"])
        yield mesh["name"],jaw,assembled("POSITION"),assembled("NORMAL"),moving


def pose_mouth(mesh, jaw, rest, normals, moving, amount):
    """Mirror the shader swivel in model space before converting Y-up to Blender."""
    positions, shading = rest.copy(), normals.copy()
    angle = jaw["max_angle_rad"] * amount
    rotation = np.array([[cos(angle),-sin(angle)],[sin(angle),cos(angle)]])
    center = np.array(jaw["hinge"][1:])
    positions[moving,1:] = (positions[moving,1:]-center) @ rotation + center
    shading[moving,1:] = shading[moving,1:] @ rotation
    if amount:
        assert (positions[moving,1] < rest[moving,1]).all()
    coords = np.ascontiguousarray(positions[:,[0,2,1]])
    coords[:,1] *= -1
    if not amount:
        assert np.allclose(coords,np.array([v.co for v in mesh.vertices]),atol=2e-6)
    mesh.vertices.foreach_set("co",coords.ravel())
    mesh.update()
    mesh.normals_split_custom_set_from_vertices(shading[:,[0,2,1]]*[1,-1,1])


def portrait(scene, actor, rig, amount, angle, width, path):
    name,jaw,*streams = rig
    mesh = bpy.data.meshes[name]
    for obj in scene.objects:
        if obj.type=="MESH":
            obj.hide_render = obj.data != mesh
    actor.location = (0,0,0)
    pose_mouth(mesh,jaw,*streams,amount)
    camera = scene.camera
    camera.data.type = "PERSP"
    camera.data.lens = 75
    eyes = jaw["eye_midpoint"]
    focus = V((0,-eyes[2]*.74,eyes[1]-.057))
    # Look just over the projecting sea-glass pendant at full aperture.
    elevation = .19 if name == "NPC_TideCantor" else .064
    view = V((sin(radians(angle)),cos(radians(angle)),elevation)).normalized()
    camera.location = focus+view * (width*75/36)
    camera.rotation_euler = view.to_track_quat("Z","Y").to_euler()
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    src = oiio.ImageInput.open(str(path))
    rgba = src.read_image(format=oiio.FLOAT)
    src.close()
    return rgba


def lipsync_preview(draft):
    path = OUT / "textures/npc_lipsync_preview.png"
    mainland = OUT / "act1_cast_pack.glb"
    scene = studio(draft)
    bpy.ops.import_scene.gltf(filepath=str(mainland))
    rigs = [*packed_jaws(GLB),*packed_jaws(mainland)]
    assert len(rigs) == 4
    k = 1 if draft else 2
    scene.render.resolution_x,scene.render.resolution_y = 316*k,304*k
    scene.cycles.samples = 4 if draft else 32
    page = np.full((780*k,1324*k,3),(8,21,29),np.uint8)
    titles = ["Elder Bellkeeper","Bridge-Keeper","Tide-Cantor","Root-Warden"]
    for idx,rig in enumerate(rigs):
        actor = bpy.data.objects[rig[0]]
        x = 181 + idx*321
        inscription(page,k,x,31,titles[idx],24,PALE)
        for row,amount in enumerate((0.,.85)):
            y = 93 + 349*row
            rgba = portrait(scene,actor,rig,amount,[22,23,-25,-22][idx],
                            [.575,.71,.64,.676][idx],path)
            dy,dx = np.ogrid[-1:1:complex(304*k),-1:1:complex(316*k)]
            glow = np.exp(-1.65*(dx**2+(dy+.17)**2))[:,:,None]
            base = [13,31,42]+glow*[59,85,78]
            rgb = rgba[:,:,:3]*255 + base*(1-rgba[:,:,3:])
            page[y*k:(y+304)*k,(x-158)*k:(x+158)*k] = np.clip(rgb,0,255)
    for y,caption in [(72,"CLOSED    /    0.00"),(421,"SPEAKING    /    0.85")]:
        rule(page,k,23,522,y)
        rule(page,k,802,1301,y)
        inscription(page,k,662,y,caption,16,GILD,False,2)
    dst = oiio.ImageOutput.create(str(path))
    dst.open(str(path),oiio.ImageSpec(page.shape[1],page.shape[0],3,oiio.UINT8))
    dst.write_image(page)
    dst.close()
    print("Lip sync",page.shape,path)


if __name__ == "__main__":
    main()
