"""Act I. Run with Blender 5.3.1 -b --factory-startup -P this_file.

Optional arguments after -- are --world, --cast, --mesh (no plate), --render
(reuse GLB) and --draft. Dimensions in millimetres. Photograph the shipped meshes.
"""
import json
import struct
import zlib
import sys
from math import cos, sin, pi, tau, radians
from pathlib import Path
from random import Random

import bpy
import numpy as np
from mathutils import Vector as V

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import build_dawnbreak_cast as loom
from build_dawnbreak_cast import (local, body, grid, lathe, tube, ring, gem, jewel,
                                  orb, shaft, feather, fin, link, kit, BATCH, O)

OUT = HERE.parents[1] / "assets/runtime"
WORLD = OUT / "dungeon_belfry.glb"
META = WORLD.with_name("dungeon_belfry_meta.json")
CAST = OUT / "act1_cast_pack.glb"
ROOMS = ("Navigators_Nave", "Pendulum_Gallery", "Spire_Crown")
CAST_IDS = ("NPC_BridgeKeeper", "NPC_TideCantor", "NPC_RootWarden",
            "Mob_BronzeSentinel", "Mob_TideLurker", "Mob_ThornStalker")
LOS = [[(2, 3), (6, 3)], [(4, 4)], [(2, 4), (6, 4)]]
BELLS = [(2, 4), (6, 4), (4, -1), (4, 9)]
ORIGINS = [(-18, 0, 0), (0, 2, 0), (18, 4, 0)]
SIGNS = (-1, 1)
GOLD, LIGHT, BRASS, RUST, DARK = "mf6ae48", "mffe597", "mbd6926", "m843923", "m48212a"
INK, NIGHT, BLUE, AZURE, LILAC = "131228", "23224b", "353782", "5066c4", "abadfc"
TEAL, SEA, JADE, MINT, HAZE = "092e40", "116077", "15a496", "7defc7", "c4ffea"
PAPER, SAND, CLAY, CHALK = "ffe9be", "d9ad7c", "a0674d", "fff9e6"
FIRE, AQUA, PINK, CORAL, WINE = "fffcb49", "a50feff", "ed6492", "ff6243", "7f203e"
STEEL, BLACK, SILVER = "s414367", "s1a1c32", "sc4def1"
BARK, MOSS, LEAF, BUD, SAP = "482333", "2b5843", "82ba47", "f7d95f", "vfa8fff"
loom.SURFACES.append(("Sap", .13, .23, [.64, .04, 1.]))
_base_pigment = loom.pigment


def pigment(key):
    if key.startswith("v"):
        return 6, _base_pigment(key[1:])[1]
    return _base_pigment(key)


loom.pigment = pigment
LIGHTS = {}
PIVOTS = {}


def block(p, size, color, bevel=0, angle=0):
    x, y, z = (s / 2 for s in size)
    with local(p, (0, 0, angle)):
        if not bevel:
            grid([[(a*x, b*y, h) for a, b in [(-1,-1),(1,-1),(1,1),(-1,1)]]
                  for h in (-z, z)], color, 0)
            return
        rows = []
        for h, cut in [(-z, 0), (z-bevel, 0), (z, bevel)]:
            u, v, t = x-cut, y-cut, bevel*(1.4 if not cut else .8)
            rows.append([(a,b,h) for a,b in [(-u+t,-v),(u-t,-v),(u,-v+t),(u,v-t),
                                             (u-t,v),(-u+t,v),(-u,v-t),(-u,-v+t)]])
        grid(rows, color, 0)


def radial(n, radius, height, phase=0):
    for i in range(n):
        a = tau*(i+phase)/n
        yield (radius*sin(a), -radius*cos(a), height), 360*(i+phase)/n


def terrace(i):
    if i == 2:
        lathe([(-2110,4800),(-1770,6270),(-1500,6410),(-1370,6480),(-815,6690),
               (-720,6900),(-370,6840),(-278,6770),(-168,6770)],
              [NIGHT,BRASS,GOLD,BLUE,BRASS,NIGHT,LIGHT,STEEL], 8, 0, phase=.5)
        for pos, a in radial(32, 6380, -1030, .5):
            with local(pos, (0,0,a)):
                jewel(O, 117, 210, AQUA if int(a/11.25)%4==0 else GOLD)
    else:
        for h, w, d, col in [(-1390,9200,550,NIGHT),(-1034,10100,220,BRASS),
                             (-735,10380,430,BLUE),(-501,10600,90,GOLD),(-315,10500,310,CLAY)]:
            block((0,0,h), (w,w,d), col, min(55,d*.36))
    for j in range(4):
        block((0,-(6200 if i==2 else 5270)-313*j,-218-208*j), (2740+290*j,392,390), [CLAY,SAND], 32)
        block((0,-(6398 if i==2 else 5468)-313*j,-100-208*j), (2580+290*j,21,35), GOLD)
    for s in SIGNS:
        for j in range(5):
            with local((s*(1680+694*j),-5240 if i!=2 else -5830,-755), (0,0,45)):
                lathe([(-620,77),(-291,245),(110,221),(334,282),(510,170)],
                      [BRASS,STEEL,BRASS,GOLD],4,0)
    for a in range(0,360,90):
        with local(angles=(0,0,a)):
            block((0,-4740,-105),(8970,458,198),[STEEL,BRASS],24)
            block((0,-4640,14),(8870,32,25),LIGHT)
            for x in range(-4,5):
                block((1000*x,-4790,15),(104,104,35),AQUA if x==0 else GOLD,0,45)


def flagstones(i):
    rng = Random(31+i)
    colors = [("e8c793","f0d7a6","dfb985","fff0c4"), ("84a7bf","95c7d0","88b5be","b5d3d5"),
              ("646797","777dad","888ac3","9594be")][i]
    for x in range(-4,5):
        for y in range(-4,5):
            with local((x*1000,y*1000,0)):
                v = rng.randrange(2)+((x+y)%2)*2
                block((0,0,-94),(983,983,188),[CLAY if not i else STEEL,colors[v]],21)
                if rng.random() < .21:
                    a = rng.choice([0,90,180,270])
                    with local(angles=(0,0,a)):
                        path = [(-453,-232,5),(-211,-144,5),(-237,-54,5),(132,77,5)]
                        tube(path,[12,10,7,1],CLAY if not i else BLUE,3,0)
                        tube([(-215,-145,6),(-38,-182,6),(44,-271,6)],[7,4,1],STEEL,3)
                if abs(x)==abs(y)==4 or (x==0 and y==0):
                    block((0,0,4),(432,432,22),BRASS,0,45)
                    block((0,0,15),(344,344,12),NIGHT,0,45)
                    block((0,0,27),(116,116,4),AQUA,0,45)
    for radius,z,col in [(1880,10,GOLD),(2020,13,BRASS),(3800,12,LIGHT)]:
        ring((0,0,z),radius,14,col,n=48,sides=4)
    for p,a in radial(16, 2000, 25):
        with local(p,(0,0,a)):
            gem(O,80,224,13,LIGHT,(90,0,0))


def arch(radius, width, depth, count, col, start=0, end=180):
    for j in range(count):
        theta = start+(end-start)*j/count
        r = radius+width*(1.09 if j==count//2 else 1)
        rows = []
        for k in (.045,.5,.955):
            a = radians(theta+(end-start)*k/count)
            rows.append([(t*cos(a), y, t*sin(a)) for t,y in
                         [(radius,-depth),(r,-depth),(r,depth),(radius,depth)]])
        grid(rows,col[j%len(col)],0)


def column(x, h, size=1):
    with local((x,0,-153),scale=(size,size,1)):
        lathe([(0,414),(305,399),(369,359),(480,313),(545,290),(h-250,225),
               (h-188,311),(h-110,322),(h,391),(h+155,376)],
              [CLAY,SAND,BRASS,GOLD,PAPER,BRASS,LIGHT,SAND,CHALK],8,0,phase=.5)
        for p,a in radial(8,246,0):
            with local(p,(0,0,a)):
                fin([(0,-24,516,37,29),(0,0,h-363,26,22),(0,3,h-249,4,7)],SAND,4)
        jewel((0,-289,h-392),111,225,AQUA)


def banner(p, length, col):
    with local(p):
        tube([(-403,0,0),(403,0,0)],42,GOLD)
        def hem(k, a):
            return 1, (64*cos(4*a)+122*cos(2*a))*(k<2)
        lathe([(-length,325,35),(-length+64,336,43),(-length*.45,346,75,31,-115),
               (8,361,49)],[GOLD,col,col],12,.3,hem)
        jewel((19,-209,-length*.48),144,311,LIGHT)
        gem((0,-49,-length-160),66,118,51,GOLD)


def nave():
    for a in (0,90,-90):
        with local(angles=(0,0,a)):
            count = 3 if a==0 else 2
            with local((0 if not a else 1490,4970,0)):
                for j in range(count+1):
                    with local((0,0,19*a/90)):
                        column(-4480+2980*j,2601)
                for j in range(count):
                    with local((-2990+2980*j,0,2580)):
                        arch(1240,248,284,11,[PAPER,SAND,PAPER])
                        arch(1130,89,231,9,[GOLD])
                        jewel((0,-327,411),155,362,FIRE)
                        tube([(0,-277,1237),(0,-315,688)],19,BRASS)
                        if j!=1:
                            banner((0,63,879),2030,BLUE)
                if not a:
                    block((0,0,4300),(9560,752,317),[CLAY,PAPER],74)
                    block((0,0,4483),(9640,823,121),GOLD,31)
                    for x in range(-4,5):
                        jewel((1100*x,-396,4285),142,137,JADE)
                        block((1100*x,0,4576),(322,494,55),BRASS,16)
                        gem((1100*x,0,4740),103,223 if x%2 else 349,101,LIGHT)
    for x in (-2000,2000):
        with local((x,1000,0)):
            lathe([(-65,459),(250,425),(331,341),(463,307),(1850,210),
                   (1950,270),(2110,238),(2490,17)],
                  [SAND,GOLD,BRASS,PAPER,BRASS,LIGHT,SAND],4,0,phase=.5)
            for a in range(0,360,90):
                with local(angles=(0,0,a)):
                    jewel((0,-192,1290),106,424,AQUA)
                    gem((0,-217,744),50,97,35,BRASS)


def bell(p, scale=1, tilt=0):
    with local(p,(0,tilt,0),(scale,)*3):
        lathe([(90,537),(0,659),(40,712),(111,708),(190,601),(231,569),(289,564),
               (508,481),(900,443),(947,462),(999,446),(1078,346),(1150,144),
               (1230,100),(1230,43),(976,63),(823,330),(425,375)],
              [DARK,BRASS,LIGHT,GOLD,BRASS,LIGHT,RUST,BRASS,GOLD,LIGHT,BRASS,GOLD,
               RUST,LIGHT,DARK,DARK,RUST,DARK],16,.66,circuit=True)
        for q,a in radial(8,472,648):
            with local(q,(0,0,a)):
                jewel(O,93,207,AQUA)
        tube([(0,0,981),(0,0,-98)],60,DARK)
        orb((0,0,-136),(147,147,171),GOLD)
        ring((0,0,1290),138,49,BRASS,(90,0,0),12,sides=5)


def window(x):
    with local((x,5000,2240)):
        arch(1170,247,205,13,[STEEL,BLUE])
        arch(1061,83,185,13,[GOLD])
        for j in range(7):
            u = (j-3)*297
            top = (1110**2-u*u)**.5
            block((u,39,(top-2134)/2),(272,98,top+2134),
                  [JADE,AZURE,SEA,AQUA,SEA,AZURE,JADE][j])
            gem((u,-45,-990+abs(j-3)*182),134,723,53,LILAC if j%2 else MINT)
        for r in (378,926):
            ring((0,-91,0),r,45,GOLD,(90,0,0),20,sides=4)
        for j in range(8):
            with local((0,-112,0),(0,45*j,0)):
                gem((0,0,609),172,309,39,(AZURE,AQUA,BLUE,LILAC))
        jewel((0,-146,0),274,349,FIRE)


def gallery():
    for s in SIGNS:
        with local((s*4870,0,0)):
            for y in range(-4,5):
                with local((0,y*1020,0)):
                    lathe([(-227,132),(213,128),(313,69),(741,51),(889,122),(966,71),
                           (1177,8)], [BRASS,GOLD,STEEL,GOLD,BRASS,LIGHT],6,0)
                if y<4:
                    gem((0,y*1020+510,487),306,357,43,BRASS,(0,0,90))
            for z in (170,815):
                block((0,0,z),(127,8430,111),GOLD,21)
            column(0,5120,.91)
        with local((s*4110,0,0)):
            block((0,0,4960),(1590,480,239),STEEL,38)
            tube([(s*431,0,4996),(s*431,0,3934)],62,BRASS)
            with local(actor='Pendulum_W' if s<0 else 'Pendulum_E'):
                bell((0,0,2610),1.08,s*18)
            ring((s*431,0,4851),145,43,GOLD,(90,0,0),12,sides=5)
    for x in (-3000,0,3000):
        window(x)
    for x in (-4500,-1500,1500,4500):
        with local((x,4950,0)):
            column(0,2240)
    lathe([(-21,448),(145,434),(182,461),(269,374),(642,357),(710,446),(798,438),
           (834,318),(857,295)], [BRASS,GOLD,BRASS,TEAL,BRASS,GOLD,STEEL,AQUA],12,0)
    ring((0,0,865),218,27,GOLD,n=12)
    for p,a in radial(8,364,458):
        with local(p,(0,0,a)):
            gem(O,82,149,42,AQUA)


def crown():
    for index,(x,y) in enumerate(BELLS):
        with local(((x-4)*1000,(4-y)*1000,0),actor="Resonant_Bell_"+str(index)):
            lathe([(-164,458),(235,442),(307,354),(445,311),(1146,255),(1280,326),
                   (1371,395),(1443,374)], [NIGHT,GOLD,BRASS,BLUE,BRASS,LIGHT,STEEL],8,0)
            for p,a in radial(4,279,801):
                with local(p,(0,0,a)):
                    jewel(O,119,331,AQUA)
            bell((0,0,1600),.63)
            gem((0,0,2760),115,238,115,AQUA)
    for s in SIGNS:
        with local((s*3750,4700,0)):
            column(0,3460,1.98)
            for j in range(3):
                with local((s*(401+j*312),0,0)):
                    lathe([(-240-56*j,366),(336+78*j,309),(3080-400*j,218),(3460-j*387,241),
                           (4940-503*j,26)], [GOLD,NIGHT,BRASS,LIGHT],5,0)
            banner((0,-738,3000),2320,WINE)
        with local((s*5170,0,0)):
            lathe([(-217,417),(172,381),(1780,303),(1980,387),(2610,11)],
                  [BRASS,BLUE,GOLD,LIGHT],6,0)
    with local((0,4730,3450)):
        arch(3200,754,501,19,[BRASS,GOLD,BRASS,RUST])
        arch(2840,267,388,23,[LIGHT,GOLD])
        arch(4015,103,265,23,[LIGHT])
        for j in range(-4,5):
            with local((0,-517,0),(0,j*18,0)):
                jewel((0,0,3533),156,377,AQUA)
        bell((0,-110,487),1.62)
        tube([(0,0,2491),(0,0,3031)],77,GOLD)
    with local((0,1100,6430),(14,0,0),actor='Shattered_Oculus'):
        for start,end,z in [(0,48,68),(56,119,-177),(124,199,0),(205,269,210),(284,359,78)]:
            with local((0,0,z),(90,0,0)):
                arch(2940,393,109,6,[LIGHT,GOLD],start,end)
                arch(3470,87,77,5,[GOLD],start,end)
        for j in range(22):
            with local(angles=(0,0,j*360/22+3)):
                gem((0,3920,50*cos(j)),118,423 if j%2 else 677,96,
                    LIGHT if j%3 else AQUA,(90,0,0))


def firepot(x,y):
    with local((x,y,0)):
        lathe([(-117,337),(212,322),(332,173),(755,143),(801,243),(941,384),
               (1016,413),(1076,401),(1076,326),(981,295)],
              [STEEL,BRASS,NIGHT,GOLD,BRASS,RUST,LIGHT,BRASS,DARK],9,.57)
        for k in range(5):
            with local(angles=(0,0,k*72)):
                fin([(111,0,1007-11*k,144,122),(175,0,1211+27*k,99,104),(109,54,1412,65,57),
                     (174,68,1580+101*cos(k),6,7)], FIRE,5)
        fin([(0,0,1016,164,168),(0,0,1417,143,158),(-76,34,1681,71,77),
             (83,40,1980,8,7)],FIRE)
        for j in range(5):
            gem((203*sin(7*j),115*cos(j),1751+117*j),19,48,16,FIRE)


def build_rooms():
    for i, fn in enumerate([nave,gallery,crown]):
        pos = [(s*4670, y) for s in SIGNS for y in (-4480,3130)]
        LIGHTS[ROOMS[i]] = [(x,-y,1470) for x,y in pos]
        with local(actor=ROOMS[i],scale=(-1,-1,1)):
            terrace(i)
            flagstones(i)
            for s in SIGNS:
                with local((s*4671,-3721,0),(0,0,0)):
                    for j in range(7):
                        a = tau*j/7+.22
                        u,v = 270*sin(a),232*cos(a)
                        fin([(u/2,v/2,-34-7*j,73,55),(u,v,110+j*17,85,57),
                             (u*1.41,v*1.36,193+48*j,4,5)], [TEAL,JADE if j%2 else MINT],4)
            for x in (-3500,-2500,2500,3500):
                for y in (-3500,3500):
                    with local((x,y,15),(0,0,45)):
                        for a in range(0,360,90):
                            with local(angles=(0,0,a)):
                                gem((0,215,0),58,154,9,GOLD,(90,0,0))
            fn()
            for x,y in pos:
                firepot(x,y)


def fittings(i):
    if i==1:
        return [("Pendulum_W",(3679,3990,0)),("Pendulum_E",(-3679,3990,0))]
    if i!=2:
        return []
    parts = [("Resonant_Bell_"+str(j),((4-x)*1000,(y-4)*1000,0))
             for j,(x,y) in enumerate(BELLS)]
    return parts+[("Shattered_Oculus",(0,-1100,6430))]


def metadata(pack):
    doc = dict(units="metres", axes="glTF +X east, +Y up, +Z south. Cells [column,row].",
               bounds="World AABBs inclusive. Tile origins are NW cell centres.",
               chambers=[])
    for i,key in enumerate(ROOMS):
        offset = V(ORIGINS[i])
        root = pack.nodes[pack.doc["scenes"][0]["nodes"][i]]
        boxes = []
        for obj in [root]+[pack.nodes[j] for j in root.get("children",[])]:
            at = obj.get("translation",O) if obj!=root else O
            for prim in pack.doc["meshes"][obj["mesh"]]["primitives"]:
                acc = pack.doc["accessors"][prim["attributes"]["POSITION"]]
                boxes.append([[a+b+c for a,b,c in zip(acc[k],offset,at)] for k in ("min","max")])
        lo = [min(box[0][j] for box in boxes) for j in range(3)]
        hi = [max(box[1][j] for box in boxes) for j in range(3)]
        lamps = [[offset.x+x/1000,offset.y+z/1000,offset.z+y/1000] for x,y,z in LIGHTS[key]]
        doc["chambers"].append(dict(name=key,translation=list(offset),bounds=dict(min=lo,max=hi),
            tile_origin=list(offset+V((-4,0,-4))),columns=9,rows=9,tile_size=1,
            los_cells=LOS[i],bell_pillars=BELLS if i==2 else [],brazier_lights=lamps,
            anchors=[(0,7),(6,0)] if i==1 else [],fittings=[k for k,_ in fittings(i)]))
    META.write_text(json.dumps(doc,indent=2)+"\n")


def bind(pack, name, parent, child):
    bones, matrices = {}, []
    points = PIVOTS[name]
    for joint, base, default in kit.BIND:
        pivot = points.get(joint,default)
        points[joint] = pivot
        delta = V(pivot)-V(points.get(base,O))
        bones[joint] = pack.node(joint,bones.get(base,parent),translation=loom.xyz(delta))
        matrix = np.identity(4)
        matrix[3,:3] = loom.xyz(-V(pivot))
        matrices.append(matrix.flatten())
    for slot,(joint,offset,angles) in kit.SOCKETS.items():
        hand = slot.startswith("Socket_Hand")
        pack.node(slot,bones[joint],translation=loom.xyz(O if hand else offset),
                  rotation=loom.quat(kit.rotation(*(O if hand else angles))))
    skins = pack.doc.setdefault("skins",[])
    pack.nodes[child]["skin"] = len(skins)
    skins.append(dict(name=name+"_Couture",skeleton=bones["Root"],joints=list(bones.values()),
                      inverseBindMatrices=pack.accessor(matrices,"MAT4")))


def export(path):
    pack = loom.Pack()
    roots = []
    for i, key in enumerate(ROOMS if path==WORLD else CAST_IDS):
        at = ORIGINS[i] if path==WORLD else (3*i,0,0)
        node = pack.node(key,translation=at)
        roots.append(node)
        if key in PIVOTS:
            child = pack.node(key+"_Cloth",node)
            bind(pack,key,node,child)
            pack.nodes[node]["extras"] = dict(jaw=loom.MOUTHS[key][0])
            pack.mesh(key,child)
        else:
            pack.mesh(key,node)
            if path==WORLD:
                for part,pivot in fittings(i):
                    joint = pack.node(part,node,translation=loom.xyz(pivot))
                    pack.mesh(part,joint,pivot)
    pack.doc.update(scene=0,scenes=[dict(name=path.stem,nodes=roots)],
                    buffers=[dict(byteLength=len(pack.binary))])
    data = json.dumps(pack.doc,separators=(",",":")).encode()
    data += b" "*(-len(data)%4)
    size = 28+len(data)+len(pack.binary)
    path.write_bytes(struct.pack("<4sIII4s",b"glTF",2,size,len(data),b"JSON")+data+
                     struct.pack("<I4s",len(pack.binary),b"BIN\0")+pack.binary)
    print(path.name,size,{k:sum(len(c)//3 for c in m.values()) for k,m in BATCH.items()})
    if path==WORLD:
        metadata(pack)
    elif path==CAST:
        loom.verify_export(CAST,CAST_IDS[:3])
    BATCH.clear()


def lamp(at, power, color, radius, target=None):
    item = link(bpy.data.lights.new("Softbox" if target else "Wick","AREA" if target else "POINT"))
    item.location = at
    item.data.energy,item.data.color = power,color
    if target:
        item.data.size = radius
        item.rotation_euler = (V(at)-V(target)).to_track_quat("Z","Y").to_euler()
    else:
        item.data.shadow_soft_size = radius


def setup(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("Early night")
    scene.world.color = (.23,.29,.52)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4 if "--draft" in sys.argv else 32
    scene.cycles.max_bounces = 5
    scene.cycles.use_denoising = True
    if sys.platform=="darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type=="METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.compression = 42
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.camera = link(bpy.data.cameras.new("Study"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.sensor_fit = "HORIZONTAL"
    for mat in bpy.data.materials:
        if mat.name in ("Aether","Lantern","Sap"):
            mat.node_tree.nodes.get("Principled BSDF").inputs["Emission Strength"].default_value = 4
    return scene


def floor(z, color):
    bpy.ops.mesh.primitive_plane_add(size=200, location=(0,0,z))
    mat = bpy.data.materials.new("Ink")
    bsdf = mat.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Base Color'].default_value = (*color,1)
    bsdf.inputs['Roughness'].default_value = .97
    bsdf.inputs['Specular IOR Level'].default_value = 0
    bpy.context.object.data.materials.append(mat)


def pack_png(path):
    """Compact the Cycles scanlines losslessly and keep all seven files byte-clean."""
    data = path.read_bytes()
    pos, stream, chunks = 8, bytearray(), []
    while pos < len(data):
        size, kind = struct.unpack_from(">I4s",data,pos)
        end = pos+size+12
        if kind==b"IDAT":
            stream.extend(data[pos+8:end-4])
        else:
            chunks.append(data[pos:end])
        pos = end
    raw = zlib.decompress(stream)
    for level in range(9,0,-1):
        packed = zlib.compress(raw,level)
        block = b"IDAT"+packed
        chunk = struct.pack(">I",len(packed))+block+struct.pack(">I",zlib.crc32(block))
        result = data[:8]+b"".join(chunks[:-1])+chunk+chunks[-1]
        if all(chr(n).encode() not in result for n in (8211,8212)):
            assert zlib.decompress(packed)==raw
            path.write_bytes(result)
            return
    raise ValueError("Check PNG encoding")


def photograph(path):
    scene = setup(path)
    if path==WORLD:
        w,h,title = 1600,900,"dungeon_belfry"
        width,look,eye = stage_world()
    else:
        w,h,title = 1800,1000,"act1_cast"
        width,look,eye = stage_cast()
    scene.camera.location = V(look)+V(eye)
    scene.camera.rotation_euler = V(eye).to_track_quat("Z","Y").to_euler()
    scene.camera.data.ortho_scale = width
    scene.render.resolution_x,scene.render.resolution_y = w,h
    scene.render.filepath = str(OUT/"textures"/(title+"_preview.png"))
    bpy.ops.render.render(write_still=True)
    pack_png(Path(scene.render.filepath))


def stage_world():
    floor(-3.2,(.009,.017,.058))
    for entry,(x,y,z,rot) in zip(json.loads(META.read_text())["chambers"],
                                [(-12.15,-3,0,25),(12.15,-3,0,-25),(0,5,0,0)]):
        root = bpy.data.objects[entry["name"]]
        root.location = (x,y,z)
        root.rotation_mode = 'XYZ'
        root.rotation_euler.z = radians(rot)
        bpy.context.view_layer.update()
        for at in entry["brazier_lights"]:
            a,b,c = V(at)-V(entry["translation"])
            lamp(root.matrix_world @ V((a,-c,b)),1000,(1,.213,.023),.61)
        lamp((x-5,y-4,z+10),1010,(1,.65,.32),5,(x,y,z))
        lamp((x+4,y+6,z+9),2800,(.28,.6,1),4,(x,y,z+1))
        lamp((x,y+3,-2.4),1650,(.09,.34,1),2)
    lamp((-19,-6,9),1320,(1,.64,.27),5,(-13,0,0))
    return 42.4,(0,.92,1.24),(0,-40,30)


def main():
    for path,which in [(WORLD,"--world"),(CAST,"--cast")]:
        if ({"--world","--cast"} & set(sys.argv)) and which not in sys.argv:
            continue
        if "--render" not in sys.argv:
            (build_rooms if path==WORLD else build_cast)()
            export(path)
        if "--mesh" not in sys.argv:
            photograph(path)





def hero_stance(i):
    # A heavy watchman's step, a narrow salt boot stance and planted root sandals.
    w,hip,chin = [(225,687,1160),(144,836,1325),(178,776,1225)][i]
    pivots = dict(Hips=(0,0,hip),Spine=(0,0,hip+131),Chest=(0,0,chin-169),
                  Neck=(0,0,chin-42), Head=(0,0,chin+26),HairBack=(0,107,chin+123),
                  CloakTop=(0,121,chin-81),CloakMid=(0,185,hip),CloakTip=(0,282,331))
    PIVOTS[CAST_IDS[i]] = pivots
    for s in SIGNS:
        side = "L" if s==1 else "R"
        x,y = s*w, s*[66,-82,111][i]
        foot,knee,h = (x,y,94),(x*.89,y-44,hip*.53),(s*w*.61,0,hip)
        pivots.update({"Foot"+side:foot,"Shin"+side:knee,"Thigh"+side:h})
        size = [1.13,.77,.94][i]
        with local((x,y,0),(0,0,s*(16 if i!=1 else 9)),(size,size,1),joint="Foot"+side):
            lathe([(0,110,162,0,-59),(36,128,189,0,-60),(61,128,187,0,-62),
                   (102,119,178,0,-52),(144,94,115),(202,86,83)],
                  [INK,BRASS,BLACK,[STEEL,SEA,BARK][i],DARK],10,.54)
            gem((0,-189,125),63,58,27,LIGHT,(35,0,0))
        with local(joint="Shin"+side):
            shaft(foot,knee,[(0,83*size),(.39,98*size),(.73,125*size),(.86,134*size),
                             (1.13,112*size)],[[STEEL,BLACK,GOLD,STEEL],
                             [TEAL,SEA,CORAL,TEAL],[BARK,MOSS,BRASS,BARK]][i],9)
            jewel((x,y-139*size,knee[2]-55),59*size,112,[AZURE,AQUA,BUD][i])
        with local(joint="Thigh"+side):
            shaft(knee,h,[(-.06,96*size),(.42,151*size),(.88,158*size),(1,125*size)],
                  [NIGHT,BLUE,INK],9)


def drape(i):
    base,h,w,d = [(412,1170,397,268),(306,1345,283,231),(237,1233,349,266)][i]
    main,shade,trim = [(BLUE,NIGHT,GOLD),(JADE,TEAL,CORAL),(MOSS,BARK,BUD)][i]
    def pleat(k,a):
        return 1+.056*cos(10*a+k*.23), (36*cos(5*a)+[35,143,96][i]*cos(a))*max(0,1-k*.118)
    with local(joint="Hips"):
        lathe([(base,w,d),(base+25,w+2,d+4),(base+77,w-9,d-7),
               (base+119,w-19,d-17),(h-385,w*.69,d*.64),(h-316,w*.64,d*.63)],
              [shade,trim,shade,main,shade],30,.27,pleat)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                fin([(62,-d-12,base+103,16,12),(116,-d-13,base+176,93,26),
                     (96,-d*.71,h-338,84,21)],shade if i!=2 else LEAF)
                gem((109,-d-41,base+224),37,79,14,trim)
        orb((0,-d*.71,h-345),(w*.76,50,62),DARK,10)
        jewel((0,-d*.71-56,h-343),69,79,[LIGHT,AQUA,FIRE][i])
    with local(joint="Chest"):
        lathe([(h-351,w*.62,d*.61),(h-214,w*.88,d*.81),(h-120,w*.9,d*.74),
               (h-46,w*.52,d*.53),(h+32,89,85)],[main,shade,main,CLAY],14)
        for j in range(2 if i!=0 else 3):
            fin([(0,-d*.85,h-309+57*j,65,21),(0,-d*.86,h-272+57*j,217-18*i,32),
                 (0,-d*.6,h-193+57*j,254-28*i,44)],
                [trim,[STEEL,SEA,MOSS][i]],8)
        jewel((0,-d-5,h-125),82,122,[FIRE,MINT,LIGHT][i])
    with local(joint="CloakTop"):
        lathe([(base-104,w*1.35,157,61,267),(base-60,w*1.33,176,51,265),
               (base+120,w*1.24,182,30,244),(h-217,w*1.12,146,0,141),
               (h-61,w*.74,128,0,112)],[trim,shade,main,shade],18,.48,pleat)


def sleeves(i, hands):
    chin,width = [(1160,312),(1325,226),(1225,262)][i]
    for s,grip in zip(SIGNS,hands):
        side = "L" if s==1 else "R"
        sh = (s*width,0,chin-131)
        elbow = (s*(width+108),-31,chin-382)
        PIVOTS[CAST_IDS[i]].update({"Shoulder"+side:(s*124,0,chin-92),
            "UpperArm"+side:sh,"Forearm"+side:elbow,"Hand"+side:grip})
        radius = [138,89,117][i]
        with local(joint="UpperArm"+side):
            shaft(sh,elbow,[(-.19,radius),(.33,radius*1.19),(.69,radius*1.13),
                            (.78,radius*1.17),(1.2,radius*.65)],
                  [[BLUE,NIGHT,GOLD,BLACK],[TEAL,JADE,CORAL,SEA],[BARK,MOSS,SAND,BARK]][i])
            with local(sh,(0,s*21,0)):
                if i==0:
                    lathe([(-91,222,204),(-61,227,211),(-30,213,196),(71,195,173),
                           (144,129,111),(195,67,61)],[BRASS,LIGHT,BLUE,STEEL,GOLD],10)
                    jewel((0,-204,21),71,92,AZURE)
                elif i==1:
                    for j in range(3):
                        fin([(s*(89+31*j),-79+19*j,-176+53*j,14,13),(s*61,-85+16*j,-62+43*j,117,43),
                             (0,-39+24*j,80+23*j,72,61)], [CORAL,[SEA,JADE,MINT][j]],7)
                else:
                    for j in range(5):
                        leaf((s*(j*58-55),-131,35-9*j),91,239,-s*(31+j*6),j)
        with local(joint="Forearm"+side):
            shaft(elbow,grip,[(-.14,radius*.61),(.27,radius*.88),(.36,radius*.99),
                  (.69,radius*.79),(.78,radius*.83),(.86,radius*.57)],
                  [DARK,GOLD,[STEEL,SEA,MOSS][i],LIGHT,BARK],9)
        with local(grip,joint="Hand"+side):
            orb(O,(76,82,92),DARK,8)
            for k in range(3):
                orb((s*18,-58,44-k*38),(57,37,21),[RUST,CLAY,BARK][i],6)
            orb((-s*56,-31,39),(33,46,57),SAND,6)


def face(i):
    chin = [1160,1325,1225][i]
    size = [1.07,.94,.98][i]
    skin,hair = [("bd6041","392035"),("985137",INK),("915336",PAPER)][i]
    with local((0,-34,chin),scale=(size,)*3,joint="Head"):
        with loom.chin_band(24,78,-68,-20):
            lathe([(-18,83,98,0,-29),(22,157,136,0,-25),(103,201,175),
                   (211,215,179),(292,183,165),(341,107,118)],
                  [CLAY,skin,skin,skin,hair],16,.22)
        orb((0,81,183),(232,151,172),hair,12)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                orb((199,0,113),(46,38,64),skin,8)
                gem((212,-28,43),23,46,21,GOLD)
                with local((84,-159,127),(0,-8,-21)):
                    orb(O,(52,16,29),INK,10)
                    orb((-2,-7,-5),(45,14,21),PAPER,9)
                    orb((-7,-19,-2),(24,9,23),[INK,TEAL,MOSS][i],8)
                    orb((-13,-26,5),(8,5,8),CHALK,6)
                    fin([(-41,-6,32,8,7),(-8,0,52,61,14),(39,7,69,32,10)],hair)
                if i==1:
                    for j in range(4):
                        orb((189+16*j,-85,158-95*j),(67-7*j,62,81),INK if j!=2 else GOLD,8)
                    gem((242,-85,-232),42,98,31,CORAL)
                    tube([(64,-169,73),(111,-152,66),(154,-113,75)],6,PAPER,5)
                else:
                    fin([(166,-72,-23,18,21),(181,-74,86,43,54),
                         (176,-64,273,66,79)],hair)
        orb((0,-177,89),((40,32,38) if i!=1 else (22,21,24)),skin,8)
        loom.speaking_mouth([(-44,-163,39),(0,-176,34),(46,-163,46)],7,WINE,5,
                            (0,-48,68),(0,-178,125))
        if i!=1:
            for j in range(-2,3):
                x=62*j
                with loom.chin_band(50,69,-55,-28) if j == 0 else local():
                    fin([(x*.8,-144,-152-106*i+42*abs(j),8,9),(x,-133,-25,67,62),
                         (x,-108,47+j*9,51,56)],hair if j%2==0 else (BARK if i==0 else SAND),7)
            for s in SIGNS:
                with local(scale=(s,1,1)):
                    tube([(12,-194,63),(71,-196,43),(136,-167,38),(183,-127,86)],
                         [22,44,32,4],hair,7)


def leaf(p, w, h, roll, i):
    with local(p,(0,roll,0)):
        feather([(0,17,-h,3,3),(0,1,-h*.43,w,35),(0,18,0,w*.16,7)],
                (LEAF if i%2 else MOSS,JADE,TEAL,MOSS,LEAF,BUD if i%2 else LEAF))


def warden():
    sleeves(0,[(-589,-293,1013),(563,-369,925)])
    with local((0,-31,1377),joint="Head"):
        lathe([(-44,241,218),(-3,252,239),(22,248,214),(89,217,204),
               (187,158,142),(218,81,66)], [GOLD,LIGHT,BLUE,STEEL,BRASS],14)
        jewel((0,-238,51),77,126,AQUA)
        for j in range(5):
            fin([(0,-24+j*26,131+11*j,44,55),(0,-77+64*j,283-10*j,55,83),
                 (0,-163+j*136,397-36*j,13,16)], [WINE,CORAL if j%2 else PINK],7)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                fin([(207,0,-169,20,16),(234,1,-91,41,98),(216,0,66,33,96)],
                    [GOLD,STEEL],6)
    with local((-589,-293,1013),(0,-10,0),joint="HandR"):
        lathe([(-950,14),(-787,52),(-715,32),(391,34),(459,65),(611,54),
               (745,84),(856,51),(1152,5)], [GOLD,RUST,DARK,GOLD,STEEL,GOLD,BRASS,LIGHT],9)
        feather([(-249,0,379,6,5),(-149,0,557,146,34),(-112,0,722,116,43),
                 (-202,0,933,4,4)],(GOLD,BRASS,DARK,RUST,LIGHT,GOLD))
        fin([(84,0,620,113,26),(155,0,702,178,41),(242,0,784,5,6)],LIGHT,5)
        jewel((0,-79,676),67,112,AZURE)
        tube([(0,-32,427),(106,-27,402),(164,31,264),(287,0,214)],
             [44,48,38,5],WINE,6)
    with local((563,-369,925),joint="HandL"):
        ring((0,0,-123),104,14,GOLD,(90,0,0),12,sides=5)
        lathe([(-622,31),(-574,129),(-538,148),(-489,112),(-304,116),
               (-284,163),(-245,146),(-175,52)], [BRASS,GOLD,DARK,FIRE,BRASS,LIGHT,BRASS],8,0)
        for p,a in radial(4,119,-404,.5):
            with local(p,(0,0,a)):
                fin([(0,0,-110,21,21),(0,0,109,15,16)],DARK,5)
        ring((0,0,-445),120,12,BRASS,n=12,sides=4)


def cantor():
    sleeves(1,[(-433,-198,799),(528,-264,1041)])
    with local((0,-2,1588),(-14,4,0),joint="Head"):
        lathe([(-36,515,439),(-2,529,454),(22,512,447),(57,378,327),(92,297,282),
               (113,247,218),(207,123,101),(253,37,32)],
              [CORAL,LIGHT,SAND,PAPER,TEAL,SAND,CLAY],22,.37)
        for j,r in enumerate([150,205,296,367,446]):
            ring((0,0,[196,153,99,66,33][j]),r,7,CLAY if j%2 else BRASS,n=24,sides=5)
        jewel((0,-297,94),61,103,AQUA)
        for j in range(3):
            with local((-231,0,108),(0,-57+j*21,0)):
                feather([(0,0,0,12,16),(11,-9,176,49,32),(47,11,312-41*j,3,3)],
                        [CORAL,MINT,JADE][j])
        for j in range(4):
            x = -491+j*26
            tube([(x,0,0),(x-25,0,-127-j*37)],7,GOLD,4)
            gem((x-25,0,-144-j*37),16,48,17,[CORAL,GOLD][j%2])
    with local((528,-264,1041),(0,10,0),joint="HandL"):
        lathe([(-1037,11),(-942,42),(-730,24),(342,29),(416,59),(499,38)],
              [GOLD,SEA,DARK,BRASS,LIGHT],9)
        for j,a in enumerate((0,31,-37)):
            ring((0,0,703),243-45*j,19-j*3,[GOLD,BRASS,LIGHT][j],(90,a,a),22,sides=5)
        for j in range(8):
            with local((0,0,703),(0,45*j,0)):
                gem((0,0,244),27,64 if j%2 else 93,28,GOLD)
        gem((0,0,703),55,117,49,AQUA)
        tube([(-116,0,519),(119,0,904)],11,LIGHT,6)
    with local((-433,-198,799),joint="HandR"):
        tube([(0,0,0),(-51,0,-123),(-97,61,-211),(-242,116,-241),(-301,157,-329)],
             [26,54,76,45,7],CORAL,8)
        jewel((-95,-66,-192),61,101,AQUA)


def amber_drop(p, h):
    with local(p):
        tube([O,(0,0,-h)],7,BRASS,4)
        jewel((0,0,-h-37),34,69,FIRE)


def elder():
    sleeves(2,[(-586,-287,884),(462,-351,752)])
    with local((0,0,1413),joint="Head"):
        lathe([(-57,216,185),(37,243,210),(161,193,154),(221,83,77)],
              [GOLD,MOSS,BARK],11,.27)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                tube([(127,0,57),(283,13,143),(404,33,157),(531,61,286),
                      (577,142,439),(704,171,555)],[91,82,55,43,33,6],BARK,8)
                for j in range(3):
                    x = 278+128*j
                    z = 124+65*j
                    tube([(x,41,z),(x+31,47,z+144),(x-63,92,z+234),
                          (x-42,106,z+364-j*41)],[48,34,21,3],[BARK,RUST,SAND],6)
                    leaf((x+44,27,z+137),48,137,123-12*j,j)
                    leaf((x+11,-27,z+55),58,143,-64+22*j,j+1)
                amber_drop((411,-12,167),222)
                amber_drop((536,47,286),165)
                for j in range(4):
                    leaf((32+j*52,-163+21*j,85+j*16),67,123,-26,j)
        jewel((0,-217,52),87,123,FIRE)
    with local((-586,-287,884),joint="HandR"):
        tube([(-122,-86,-869),(-148,9,-713),(-48,47,-443),O,(-185,-29,432),
              (-323,-62,653),(-302,-57,839),(-179,-43,932),(-55,-32,874),
              (-48,-41,756),(-127,-73,703)],[24,56,31,43,63,74,71,55,46,34,6],
             [BARK,RUST,BARK,BARK,RUST,BARK,RUST,BARK,RUST,GOLD],9)
        amber_drop((-191,-54,881),154)
        for j in range(4):
            leaf((-182,-33,452+j*31),65,181,31+j*42,j)
        for j in range(3):
            ring((-37-j*13,-11,119+38*j),56,13,LIGHT,(0,-26,0),9,sides=4)
    with local((462,-351,752),joint="HandL"):
        amber_drop((0,0,0),213)
        amber_drop((77,0,0),149)


def sentinel():
    lathe([(494,263,225),(607,410,311),(801,331,281),(915,377,296),(1222,561,397),
           (1377,520,353),(1454,348,288)], [BRASS,BLACK,GOLD,STEEL,BRASS,DARK],12,.48)
    with local((0,-381,1092),(86,0,0)):
        for r,z,t,col in [(271,0,53,GOLD),(212,44,32,DARK),(161,72,17,AQUA)]:
            ring((0,0,z),r,t,col,n=16,sides=5)
        for p,a in radial(10,267,39):
            with local(p,(0,0,a)):
                gem(O,48,111,46,LIGHT,(90,0,0))
        orb((0,0,47),(142,142,111),AQUA,12)
        gem((0,0,149),46,115,38,LIGHT,(90,0,0))
    lathe([(1307,217),(1433,246),(1626,252),(1661,311),(1701,296),(1799,209),
           (1836,86)], [DARK,BLACK,GOLD,LIGHT,BRASS,GOLD],12,.7)
    ring((0,0,1871),85,28,GOLD,(90,0,0),12,sides=5)
    jewel((0,-251,1648),64,139,GOLD)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            gem((96,-233,1560),79,33,17,AQUA,(0,-13,21))
            for j in range(3):
                gem((42+j*46,-231+j*18,1445),13,63,14,BRASS)
            with local((332,s*83,0),(0,0,16)):
                lathe([(0,193,248,0,-36),(78,231,283,0,-36),(139,228,267,0,-37),
                       (261,175,179),(344,122,142),(452,149,157),(545,129,137)],
                      [BLACK,BRASS,STEEL,GOLD,BLACK,DARK],9,.55)
                jewel((0,-206,257),103,142,AQUA)
                orb((-55,0,493),(165,167,143),BLACK,9)
            with local((596,0,1385),(0,18,0)):
                lathe([(-209,356,379),(-151,382,388),(-117,361,371),(43,334,364),
                       (181,274,301),(246,169,215),(263,111,117)],
                      [RUST,LIGHT,BRASS,BRASS,GOLD,STEEL],10,.69)
                tube([(33,-302,156),(94,-346,59),(41,-377,31),(104,-393,-125)],
                     [8,19,21,6],DARK,5)
                for j in range(3):
                    gem((-119+73*j,-368,-97),28,52,24,GOLD)
                fin([(252,0,87,104,121),(344,0,226,73,71),(379,0,377,6,9)],GOLD)
            hand=(869,-336,786 if s<0 else 581)
            shaft((557,0,1263),hand,[(0,141),(.31,121),(.43,144),(.49,214),(.58,221),
                  (.81,166),(.87,171),(1,116)], [BLACK,AQUA,DARK,GOLD,BRASS,LIGHT,DARK],9)
            orb(hand,(168,162,165),STEEL,9)
            for k in range(3):
                orb((hand[0]+91-k*84,-453,hand[2]-22),(51,84,119),BRASS,7)
    with local((-869,-336,786),(8,-12,0)):
        lathe([(-647,46),(-520,85),(-467,54),(371,53),(440,102),(503,99)],
              [GOLD,BRASS,DARK,LIGHT,GOLD],9)
        bell((0,0,451),.49)
        gem((0,0,1218),71,172,78,LIGHT)


def lurker():
    tail = [(0,160,511),(-230,547,371),(-548,667,228),(-837,522,291),
            (-1084,455,681),(-1154,457,1072)]
    tube(tail,[279,249,167,111,81,12],[TEAL,SEA,JADE,TEAL,CORAL],10)
    for j in range(5):
        x,y,z = tail[j]
        fin([(x,y,z,78,94),(x-67,y+56,z+216,119,51),
             (x-143,y+82,z+340+55*cos(j),4,5)], [WINE,CORAL],6)
    for j in range(3):
        with local((0,273-j*202,604+48*j),(18,0,0)):
            lathe([(-274,221,157),(-146,383,197),(51,459,218),(132,454,204),
                   (216,341,157),(268,144,71)], [TEAL,SEA,JADE,MINT,"j197385"],12,.5)
    for j in range(7):
        x = (j-3)*141
        with local((x,-101,827),(0,x*.066,0)):
            h = 557-76*abs(j-3)+58*cos(3*j)
            fin([(0,0,-122,111,83),(0,21,178,71,72),(32,76,h-56,43,41),
                 (16,104,h,14,18)], [WINE,CORAL,PINK],6)
            tube([(0,12,136),(67,52,h*.5),(135,51,h*.81)],
                 [43,27,17],CORAL,5)
    with local((0,-468,681)):
        lathe([(-286,176,132),(-195,358,201),(-121,436,243),(-72,429,251),
               (62,401,264),(182,271,176),(217,151,108)],
              [SAND,MINT,INK,JADE,"j179998",SEA],12,.55)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                orb((221,-106,96),(164,152,132),TEAL,10)
                orb((225,-225,101),(93,49,82),FIRE,10)
                gem((235,-275,112),23,67,13,INK)
                tube([(93,-192,173),(241,-188,247),(367,-156,215),(506,-37,318)],
                     [39,78,49,7],["j15adaa",JADE,MINT],8)
                for j in range(4):
                    x = 56+77*j
                    fin([(x,-258+24*j,-171+14*j,4,4),(x,-243+23*j,-59,28,21)],PAPER,5)
                for j in range(3):
                    gem((326+j*22,-182+j*23,10-j*32),21,12,13,AQUA)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            tube([(156,138,471),(611,381,344),(411,128,112),(484,-107,58)],
                 [179,222,92,55],[JADE,TEAL,SEA],9)
            for j in range(3):
                fin([(336+121*j,-183,0,52,109),(466+51*j,-71,96+9*j,59,91)],MINT)
            tube([(291,-113,626),(586,-123,561),(692,-217,477),(799,-418,386)],
                 [184,166,135,121],[TEAL,"j146473","j1f9291"],9)
            orb((658,-167,502),(175,156,163),"j177379",9)
            with local((819,-445,368),(9,0,15)):
                orb((0,0,0),(226,215,196),"j138293",10)
                for j in range(3):
                    fin([(-122+104*j,0,87+13*j,82,73),(-85+131*j,31,211,61,44),
                         (-79+181*j,12,319,7,9)],CORAL,5)
                for j in SIGNS:
                    tube([(98*j,-104,6),(197*j,-233,2),(151*j,-366,24),(41*j,-448,131)],
                         [113,92,51,3],[JADE,MINT,PAPER],7)
                    gem((109*j,-272,16),63,86,42,CORAL,(0,j*67,0))


def hound():
    # Spine is higher at the shoulders. Rear hocks fold forward under the pelvis.
    tube([(0,672,618),(0,291,572),(0,-197,816),(0,-483,818),(0,-713,568)],
         [223,187,361,292,166],[BARK,INK,BARK,INK],11)
    tube([(0,637,658),(131,974,654),(362,1189,991),(546,1142,1107),
          (648,923,1089),(759,764,1167)],[75,125,94,58,27,6],[BARK,BARK,WINE,PINK,SAP],8)
    for j in range(5):
        z = 997+139*cos(.91*j)
        y = -428+225*j
        fin([(0,y,z-319,148,136),(0,y+71,z+39,92,78),
             (0,y+289,z+451-j*46,7,9)], [BARK,SAP if j%2==0 else PINK],7)
    for s in SIGNS:
        with local(scale=(s,1,1)):
            for j in range(5):
                x = 281-14*j
                y = -353+189*j
                z = 921-j*41
                tube([(49,y,z),(x,y+34,z-46),(x+34,y-35,z-223),(116,y-86,z-344)],
                     [78,84,49,16],[RUST,BARK,BRASS],7)
                fin([(x,y,z-143,71,105),(x+96,y+30,z+37,55,67),
                     (x+211,y+212,z+211,4,7)], [WINE,SAP],5)
            for front in (False,True):
                y = -621+s*96 if front else 552+s*152
                path = ([(217,-304,796),(391,-279,439),(396,y+61,197),(422,y,81)] if front
                        else [(199,662,652),(327,463,387),(337,755,224),(293,y,82)])
                for j,(a,b) in enumerate(zip(path,path[1:])):
                    r = [164,105,73][j]
                    shaft(a,b,[(-.07,r*.86),(.27,r*1.04),(.92,r*.65),(1.05,r*.57)],
                          [BARK,INK,RUST][j],9)
                    orb(b,(r*.71,r*.68,r*.66),[BARK,INK,BARK][j],8)
                for j in range(3):
                    a,b,c = path[0]
                    fin([(a+153-19*j,b-98+72*j,c-344+53*j,5,6),(a+139+7*j,b-106+76*j,c-98-23*j,74,79),
                         (a+73+12*j,b+64*j,c+53+21*j,59,61)],[RUST,BARK if j%2==0 else WINE],6)
                x = path[-1][0]
                lathe([(0,123,128,x,y-37),(57,142,166,x,y-43),(147,91,97,x,y)],
                      [INK,BARK],8)
                for k in range(3):
                    fin([(x-88+k*87,y-224,9,24,53),(x-56+k*55,y-140,94+k*9,42,37)],SAND,5)
                ring((x,y+21,161),88,18,GOLD,n=9,sides=4)
    with local((0,-835,581),(-13,0,0)):
        lathe([(-203,149,133,0,-81),(-143,182,214,0,-86),(-93,174,213,0,-101),
               (-24,221,219,0,-62),(109,237,211),(202,166,153)],
              [BARK,INK,RUST,BARK,INK],10,.57)
        orb((0,-293,-41),(104,59,51),BLACK,8)
        jewel((0,-208,132),51,114,SAP)
        for s in SIGNS:
            with local(scale=(s,1,1)):
                fin([(127,0,47,94,93),(217,49,189,102,77),(271,207,414,6,5)],BARK,7)
                gem((231,-5,226),47,141,34,PINK,(-25,22,0))
                gem((122,-201,57),73,32,28,SAP,(0,-22,27))
                tube([(27,-198,64),(153,-183,154),(278,-46,162),(364,104,213)],
                     [24,68,46,5], [BARK,RUST,BARK],6)
                fin([(127,-246,-189,5,6),(149,-207,-59,31,29)],PAPER,6)
                for j in range(3):
                    fin([(183+51*j,-109,-168+46*j,6,6),(217,-43,25+j*37,82,79),
                         (292+j*47,95,142+42*j,6,13)], [BARK,INK],6)


def embroidery(i):
    # Split hems, hammered rivets, and the particular tools used by each office.
    h = [1160,1325,1225][i]
    with local(joint="Hips"):
        z,w,d = [(412,397,268),(306,283,231),(237,349,266)][i]
        for s in SIGNS:
            with local(scale=(s,1,1)):
                for j in range(4):
                    gem((117,-d-36+16*j,z+283+38*j),9,15,7,LIGHT)
                tube([(16,-d-21,z+142),(41,-d*.85,(z+h-351)*.5),
                      (31,-d*.75,h-363)],9,GOLD,5)
                for j in range(3):
                    with local((w*.7,-98+j*65,h-406),(0,12,23*j)):
                        gem((0,0,-63),31,105,22,[GOLD,CORAL,LEAF][i])
        if i==0:
            with local((263,-172,705),(0,12,26)):
                lathe([(-117,74,59),(0,97,64),(21,102,69),(69,82,58)],
                      [BARK,DARK,RUST],8,.5)
                jewel((0,-69,-21),26,39,LIGHT)
    if i==0:
        with local((-589,-293,1013),(0,-10,0),joint="HandR"):
            for z in [-569,-524,270,314,358]:
                ring((0,0,z),35,11,GOLD,n=9,sides=4)
            gem((-149,-43,613),48,122,17,BLUE)
            gem((-149,-57,613),22,64,8,AQUA)
        with local((563,-369,925),joint="HandL"):
            for p,a in radial(4,114,-405):
                with local(p,(0,0,a)):
                    gem(O,37,77,11,BRASS)
            gem((0,0,-652),46,81,39,FIRE)
    elif i==1:
        with local((0,-2,1588),(-14,4,0),joint="Head"):
            for j in range(22):
                with local(angles=(0,0,j*360/22+3)):
                    tube([(0,-221,127),(0,-435,39)],6,SAND,5)
        with local(joint="Chest"):
            for k in range(11):
                x = (k-5)*33
                orb((x,-244+.0029*x*x,1166+.003*x*x),(14,15,16),PAPER,6)
    else:
        with local(joint="Chest"):
            for s in SIGNS:
                for j in range(4):
                    leaf((s*(99+61*j),-223+23*j,1167-13*j),58,169,-s*(19+j*8),j)


def etching(i):
    if i==3:
        for s in SIGNS:
            with local(scale=(s,1,1)):
                with local((596,0,1385),(0,18,0)):
                    for p,a in radial(10,369,-87,.5):
                        orb(p,(22,26,28),LIGHT,7)
                    jewel((0,-362,38),65,115,TEAL)
                with local((332,s*83,0),(0,0,16)):
                    for j in range(3):
                        gem((82*j-86,-292,128),18,38,19,GOLD)
                tube([(121,-308,752),(212,-282,790),(353,-106,863)],18,BRASS,6)
                for j in range(4):
                    gem((118+48*j,-318+31*j,702),19,59,16,GOLD)
                jewel((209,-131,1529),53,93,BRASS)
                with local((91,-262,1700),(0,0,16)):
                    gem(O,39,73,21,LIGHT)
        with local((-869,-336,786),(8,-12,0)):
            for j in range(4):
                ring((0,0,-309+j*73),61,13,GOLD,n=10,sides=4)
    if i==4:
        for s in SIGNS:
            with local(scale=(s,1,1)):
                for j in range(4):
                    orb((335+80*j,-285+6*j,692-j*35),(56,31,43),
                        ["j0e627d",AQUA,"j18bfa9",MINT][j],7)
                    gem((66+j*83,-698+25*j,675),15,23,11,AQUA)
                for j in range(3):
                    with local((383,22+146*j,702),(0,47,0)):
                        fin([(0,0,-92,59,52),(0,0,123,128,112),
                             (37,52,307,4,5)],["j196787","j27c2af"],7)
                for j in range(3):
                    tube([(253,-421,546),(422,-493,491+59*j),(566,-551,512+121*j)],
                         [41,24,5],[TEAL,MINT],5)
    if i==5:
        for s in SIGNS:
            with local(scale=(s,1,1)):
                tube([(16,-533,973),(213,-512,891),(281,-619,658),(135,-692,487)],
                     [71,98,63,13],[INK,BARK,RUST],7)
                for j in range(5):
                    fin([(212,-562+88*j,672+22*j,34,32),(306,-510+83*j,858+12*j,92,93),
                         (471,-375+114*j,1061+43*j,7,9)],[BARK,WINE if j%2 else INK],7)
                    gem((356,-542+88*j,846+13*j),27,79,36,SAP,(-35,14,0))
                for j in range(4):
                    x,y,z = 338-14*j,-347+189*j,751-j*41
                    tube([(x-26,y+51,z+141),(x+31,y,z+47),(x+4,y-87,z-78),
                          (x-137,y-78,z-112)],[26,38,23,7],[BARK,RUST,GOLD],6)


def build_cast():
    for i, fn in enumerate([warden,cantor,elder,sentinel,lurker,hound]):
        with local(actor=CAST_IDS[i]):
            if i<3:
                hero_stance(i)
                drape(i)
                face(i)
                embroidery(i)
            else:
                etching(i)
            fn()


def stage_cast():
    floor(-.004,(.017,.026,.067))
    # Reposition the roots for the photograph only. Rig-space soles remain at zero.
    for i,key in enumerate(CAST_IDS):
        root = bpy.data.objects[key]
        x = (i%3-1)*3.02
        y = 4.6 if i<3 else -4.01
        root.location = (x,y,0)
        root.rotation_mode = "XYZ"
        root.rotation_euler.z = radians([17,-7,-15,25,-24,49][i]+180)
        tint = [(.39,.55,1),(.1,.78,.86),(.64,.91,.31),(1,.49,.18),
                (.12,.8,.89),(.69,.24,1)][i]
        lamp((x-1.6,y-2.8,3.8),174,(1,.69,.43),2.6,(x,y,1))
        lamp((x+.86,y+1.23,2.4),208,tint,1.8,(x,y,1))
        lamp((x,y-2,1.44),39,(.69,.84,1),1.6,(x,y,.9))
    return 9.02,(0,0,1.09),(0,-30,7.8)


if __name__=="__main__":
    main()
