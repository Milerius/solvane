"""Grand Mainland in metres. X east, Z south, Y up. Positions snap to cell centres."""

from pathlib import Path

OUT = Path(__file__).resolve().parents[3] / "assets/runtime"
CHUNKS = ("valdoria_runtime.glb", "solmere_chunk.glb", "aethelwood_chunk.glb")
WIDTH, DEPTH = 480, 420
WEST, NORTH = -98, -134
SEA = -0.35
BLOCKED, GRASS, STONE, BRIDGE, WATER, WOOD = range(6)
WALK = (GRASS, STONE, BRIDGE, WOOD)
SPAWN = (-74, 62)
POND = (-27, 31)
SPRING = (-23, -88)
SPRING_RIM, TOWER_BASE = 5.0, 3.6
SPRING_WATER = SPRING_RIM - 0.21
FALL = (-45, -1)
OAK = (-28, 11)
DOOR = (-13, 9)
PORTAL = (7.25, 8.25, -23.25)
STAND = (7, -21)
YAW = 0
WAYSTONES = [(7, -13), (65, 14), (-23, -70)]
CENTRES = [(-16, 18), (76, 14), (-23, -79)]
DOCKS = [("solmere", (88, -49.5), -1571), ("aethelwood", (18.5, -95), -3142)]
# The first and last tangents keep the long side of the hull beside each pier.
SAIL = [(88, -52.25), (75, -52.25), (62, -52.5), (49, -56), (37, -63),
        (26, -72), (22, -83), (22, -95)]

DISTRICTS = [
    ("sky_harbor", "Sky-Harbor & Customs Arcade", [15, 18], (-69, 32)),
    ("sun_road", "Sun-Road & Market Plaza", [18, 21], (-16, 18)),
    ("belfry", "Sunwheat Pastures & Sunken Belfry", [21, 25], (7, -17)),
    ("tidal_causeway", "Tidal Causeway & Reed Marshes", [25, 28], (60, 14)),
    ("drowned_abbey", "Drowned Abbey & Emerald Terraces", [28, 32], (76, 14)),
    ("suntide", "Tide-Cantor Quay & Salt Reefs", [32, 35], (88, -29)),
    ("heartwood", "Heartwood Glades & Moss Terraces", [35, 38], (-34, -60)),
    ("overleaf", "Overleaf Orchard & Hollow Grove", [38, 41], (-65, -88)),
    ("root_crown", "Root-Warden Spring & Canopy Citadels", [41, 45], (-23, -79)),
]

# Preserve the order of the six founding encounters. Each square has 13 m of dry floor.
# District index, encounter key, species, tier, X, Z, level in metres above datum.
CLEARINGS = [
    (1, "plaza_patrol", "bell_hound", 1, 4, 24, 4),
    (0, "waterfall_prowler", "bell_hound", 1, -69, 4, 5),
    (4, "abbey_watch", "tide_sentinel", 2, 115, 19, 6),
    (5, "quay_wardens", "tide_sentinel", 1, 87, -27, 1),
    (6, "glade_spirits", "thorn_wisp", 1, -41, -62, 6),
    (8, "monolith_guard", "thorn_wisp", 3, -40, -90, SPRING_RIM),
    (0, "customs_green", "wild_bell_hound", 1, -63, 38, 3),
    (1, "west_span", "bell_hound", 2, -76, 21, 4),
    (2, "sunwheat_lee", "wild_bell_hound", 2, -9, 47, 5),
    (2, "bronze_ridge", "bronze_sentinel", 3, 19, -3, 7),
    (3, "reed_walk", "tide_lurker", 1, 60, 36, 1),
    (3, "coral_steps", "tide_sentinel", 2, 87, 47, 1),
    (4, "lavender_bank", "cloister_sentinel", 2, 117, 41, 3),
    (5, "salt_reef", "tide_lurker", 3, 115, -23, 2),
    (6, "moss_gate", "briarback", 1, -66, -64, 7),
    (7, "amber_grove", "thorn_stalker", 2, -69, -91, 7.5),
    (7, "orchard_rise", "briarback", 2, -54, -113, 8),
    (8, "root_crown", "thorn_stalker", 3, -23, -115, 5),
]

# The first twelve keep their regional order. IDs 12 through 43 belong to Dawnbreak.
GATHER = [
    (1, "ley_herb", -27, 15), (0, "ley_herb", -60, 11),
    (1, "ley_herb", -19, 32), (2, "ley_herb", 16, -16),
    (4, "tide_pearl", 81, 19), (3, "tide_pearl", 61, 25),
    (4, "tide_pearl", 109, 8), (5, "tide_pearl", 95, -31),
    (6, "amber_sap", -29, -59), (7, "amber_sap", -60, -92),
    (8, "amber_sap", -16, -82), (8, "amber_sap", -13, -110),
    (0, "driftwood", -80, 48), (2, "sunwheat", -19, 45),
    (2, "sunwheat", 2, 41), (2, "tally_ore", 15, 32),
    (3, "salt_reed", 69, 40), (3, "salt_reed", 96, 44),
    (5, "driftwood", 78, -34), (5, "salt_reed", 123, -22),
    (6, "heartwood_timber", -57, -61), (7, "heartwood_timber", -66, -102),
    (7, "ley_herb", -49, -103), (8, "driftwood", 7, -95),
]

PLACES = {
    "valdoria_arrival_pier": SPAWN, "valdoria_customs_arcade": (-74, 49),
    "valdoria_sun_road": (-65, 18), "valdoria_bridge": (-45, 18),
    "valdoria_kip": (-58, 19), "valdoria_market_plaza": CENTRES[0],
    "valdoria_bakers_court": (-5, 15), "valdoria_bellwrights_yard": (12, 8),
    "valdoria_guild_shrine_door": DOOR, "valdoria_tally_altar": (-21, 12),
    "valdoria_waystone_arch": WAYSTONES[0], "valdoria_east_gate": (25, 14),
    "valdoria_sunwheat_pastures": (-9, 47), "valdoria_ruined_bell_tower": (12, 41),
    "valdoria_sunken_belfry_terrace": STAND, "Bridge_Valdoria_Solmere": (41, 14),
    "solmere_abbey_terrace": CENTRES[1], "solmere_upper_cloister": (114, 9),
    "solmere_waystone_arch": WAYSTONES[1], "solmere_sea_arch_bridge": (96, 14),
    "solmere_ferry_quay": DOCKS[0][1], "solmere_reed_marshes": (60, 36),
    "solmere_coral_stepping_stones": (102, 44), "solmere_tidal_lookout_spire": (124, 9),
    "Bridge_Valdoria_Aethelwood": (-26, -43), "aethelwood_heartwood_glades": (-41, -62),
    "aethelwood_overleaf_orchard": (-69, -91), "aethelwood_moss_terraces": (-66, -64),
    "aethelwood_ritual_circle": CENTRES[2], "aethelwood_waystone_arch": WAYSTONES[2],
    "aethelwood_watchtower_terrace": (-1, -110), "aethelwood_cove_pier": DOCKS[1][1],
}


def point(i):
    return WEST + 0.25 + 0.5 * (i % WIDTH), NORTH + 0.25 + 0.5 * (i // WIDTH)


def index(x, z):
    i, j = int((x - WEST) // 0.5), int((z - NORTH) // 0.5)
    if not (0 <= i < WIDTH and 0 <= j < DEPTH):
        raise ValueError(f"Outside the mainland at {(x, z)}")
    return j * WIDTH + i
