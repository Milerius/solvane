"""One metre grid in GLB XZ. Blender helpers use (east, south, height) in mm."""

from dataclasses import dataclass
from pathlib import Path

OUT = Path(__file__).resolve().parents[3] / "assets/runtime"
SIGNS = (-1, 1)
ROOMS = [(0, 0, 6, 6), (-19, 1, 6, 7), (-40, 2.4, 7, 8)]
GATES = [
    ("Gate_Nave_North", 3, -6.5, 0, 1, (0, 0.5, -7.2)),
    ("Gate_Gallery_North", 3.5, -26.5, 1, 2.4, (0, 1.7, -27.2)),
]
EXIT = "Door_Sanctum_Exit", (0, 3, -48.5)
BELLS = [(-2, 0), (2, 0), (0, -5), (0, 5)]
STELE = (-4, 0, 4)
CHEST = (-4, 3, -47)
PORTALS = [("Entrance_SunkenBelfry", (-1.75, 0, -4.68)), ("Entrance_SilentCrypt", (59, 2, -4.78))]
# X, Y, Z in metres. Match the live six-nearest fixture selection.
LAMPS = [
    [(s * x, y, z) for x, y, z in pairs for s in SIGNS]
    for pairs in (
        [(3.1, 1.52, 6.72), (6.65, 1.52, -3.58), (1.75, 1.84, -8.42)],
        [(4.12, 2.52, -11.42), (6.78, 2.52, -21.15), (3.24, 2.52, -26.69), (2.03, 3.04, -28.42)],
        [(4.21, 3.92, -31.34), (7.74, 3.92, -40.86), (6.32, 4.52, -46.74), (2.75, 4.52, -48.66)],
    )
]
LIGHT = [("#6E8FA8", "#FF9B3D", 0.48), ("#A58569", "#FFB259", 0.54), ("#564157", "#D98236", 0.46)]


@dataclass(frozen=True)
class Theme:
    name: str
    chambers: tuple
    stone: tuple
    roof: tuple
    paving: tuple
    banner: str
    trim: str
    enamel: str
    dark: str

    @property
    def bell(self):
        return self.name == "belfry"

    def cover(self, i):
        if i == 0:
            return [(-4, 4)] + [(s * 2, -1 if self.bell else 1) for s in SIGNS]
        if i == 1:
            return [(x if self.bell else -x, z) for x, z in [(0, 0), (-3, -2), (3, 2), (-4, 3)]]
        return BELLS + [(-1, -1), (-1, 0), (0, -1), (0, 0), (-4, -7)]


BELFRY = Theme(
    "belfry",
    ("Navigators_Nave", "Pendulum_Gallery", "Spire_Crown"),
    ("4c5265", "8f8781", "bdac93", "d9c8a9"),
    ("283d62", "365882", "47749a", "6093b6"),
    ("b7ad9c", "ccac89", "ae9381"),
    "c13833",
    "ffc05b",
    "258c87",
    "2a314a",
)
CRYPT = Theme(
    "crypt",
    ("Silt_Steps", "Counterweight_Hall", "Wardens_Vault"),
    ("303850", "56677c", "75878b", "b3c5b7"),
    ("633d4c", "93443c", "af5546", "d76e48"),
    ("8da5a5", "9e9288", "857c87"),
    "066b78",
    "e5b870",
    "53bfa5",
    "1c233b",
)


def mm(p):
    x, y, z = p
    return round(x * 1000), round(z * 1000), round(y * 1000)


def dais(z):
    return min(600, max(0, (-43 - z) * 200))


def span(i, dz):
    _, _, w, h = ROOMS[i]
    left = -w + max(0, 3 - h + abs(dz))
    cut = 2 if dz > 0 else 3
    return left, w - max(0, cut - h + abs(dz))


def field(theme, i):
    z0, y, w, h = ROOMS[i]
    for dz in range(-h, h + 1):
        a, b = span(i, dz)
        blocks = theme.cover(i)
        mask = sum(1 << (x + w) for x in range(a, b + 1) if (x, dz) not in blocks)
        yield z0 + dz, round(1000 * y) + dais(z0 + dz), mask


def metadata(theme):
    chambers = []
    for i, (z, y, w, h) in enumerate(ROOMS):
        rows = list(field(theme, i))
        fill, fire, luma = LIGHT[i]
        chambers.append(
            dict(
                name=theme.chambers[i],
                translation=[0, y, z],
                tile_origin=[-w, y, z - h],
                columns=w * 2 + 1,
                rows=h * 2 + 1,
                tile_size=1,
                walkable=sum(m.bit_count() for _, _, m in rows),
                walk_mask=[r[2] for r in rows],
                height_mm=[r[1] for r in rows],
                combat_origin=[-6, y, z - 6],
                los_cells=[[x + w, r + h] for x, r in theme.cover(i)],
                bell_pillars=[[x + w, r + h] for x, r in BELLS] if i == 2 else [],
                brazier_lights=LAMPS[i],
                light=dict(fill=fill, flame=fire, luma=luma),
                bounds=dict(
                    min=[-w - 0.5, y, z - h - 0.5], max=[w + 0.5, y + (0.6 if i == 2 else 0), z + h + 0.5]
                ),
            )
        )
    corridors = []
    for name, width, north, low, high, pivot in GATES:
        corridors.append(
            dict(
                gate=name,
                pivot=pivot,
                width=width,
                length=5,
                z=[north, north - 5],
                y=[low, high],
                lanes=[-1, 0, 1],
                treads_mm=[round((low + (high - low) * (j + 0.5) / 5) * 1000) for j in range(5)],
                swing_degrees=98,
                duration_ms=1100,
            )
        )
    return dict(
        schema="solvane.spine.v1",
        units="metres",
        axes="+X east, +Y up, -Z north",
        bounds="Inclusive walk envelopes. Masks use local bit X from the northwest.",
        shell_margin=35,
        chambers=chambers,
        corridors=corridors,
        foreground_fx_mode=17,
        sockets={
            "Stele_Resonance": STELE,
            "South_Entry_Arch": [0, 0, 6],
            EXIT[0]: EXIT[1],
            "Relic_Coffer": CHEST,
            "Zenith_Oculus": [0, 10.1, -46],
            **{
                f"Resonant_Bell_{i}": [x, (2400 + dais(z - 40)) / 1000, z - 40]
                for i, (x, z) in enumerate(BELLS)
            },
        },
        facade=dict(zip(("name", "trigger"), PORTALS[0 if theme.bell else 1])),
    )
