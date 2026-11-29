#!/usr/bin/env python3
"""Generate marshworks/src/gen.rs from the tech tree.

Sources:
  data/good_types.json   Monster Workshop's 185 goods (which hold all of django's tech tree)
  data/marsh_goods.json  the goods Marshworks adds so that every recipe can be made
  SITES below            every building: what it makes, what it lends, what it costs to build
  RAW below              where each raw good comes from (a wild spot or a planted field)

Checks, before writing anything:
  - every tag list a recipe asks for (inputs and tools) is matched by some good,
    counting the varieties a good can carry over from its inputs
  - every good is made somewhere (a site's recipes, or a raw source)
  - starting from the town you begin with, every good and every building can be reached

Run:  python3 -I marshworks/tools/gen_data.py
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)

# ---------------------------------------------------------------------------------------------
# Sites. kind: work (a workshop or bench), field (planted crop rows), spot (a dug pit/grove on
# wild ground), store, drop, home, hall, work-of-heaven plinth, road, bridge.
# size: footprint in tiles (w, h); the front row below it holds IN pad, DOOR, OUT mat.
# build: list of tag lists pushed into the site (one good each), then built with `skill`.
# lends: tool tags the site always has (Monster Workshop's "lends").
# ---------------------------------------------------------------------------------------------
SITES = [
    # --- the town you start with ---
    dict(id="hall", label="Gathering Hall", kind="hall", size=(4, 3), start=True,
         about="The magistrate's yamen. Folk and monsters come here to join; you set the purses here."),
    dict(id="workbench", label="Workbench", kind="work", size=(2, 1), start=True,
         recipes=["rush_rope", "cotton_slivers", "cotton_seeds", "rope", "spool", "cotton_bow", "club",
                  "basket", "primitive_tongs", "double_tongs", "safflower_seeds"],
         lends=[["cotton gin"], ["cotton bow"], ["saw"]],
         build=[["log"], ["log"], ["rope"]], skill="carpentry", renown=20),
    dict(id="builders_bench", label="Builders' Bench", kind="work", size=(3, 1), start=True,
         recipes=["workbench_kit", "kiln_kit", "spinnery_kit", "dye_house_kit", "indigo_house_kit",
                  "loom_house_kit", "bin_kit", "cotton_gin", "spinning_wheel", "waist_loom"],
         lends=[["saw"], ["chisel"], ["hammer"]],
         build=[["log"], ["log"], ["log"], ["rope"], ["stone"]], skill="carpentry", renown=60),
    dict(id="mason_bench", label="Mason's Bench", kind="work", size=(2, 1), start=True,
         recipes=["stone_hammer", "stone_anvil", "millstones", "roll_crusher"],
         lends=[["hammer"], ["chisel"]],
         build=[["stone"], ["stone"], ["log"]], skill="stone_carving", renown=40),
    dict(id="bin", label="Bin", kind="store", size=(2, 2), start=True, slots=48,
         build=[["bin kit"]], skill="carpentry", renown=10),
    dict(id="sawpit", label="Sawpit", kind="work", size=(3, 1), start=True,
         recipes=["planks", "roller"], lends=[["saw"], ["chisel"]],
         build=[["log"], ["log"], ["rope"]], skill="carpentry", renown=30),
    dict(id="granary", label="Granary", kind="drop", size=(3, 2), start=True, accepts="food",
         build=[["plank"], ["plank"], ["plank"], ["rope"], ["stone"]], skill="carpentry", renown=40),
    dict(id="market", label="Market", kind="drop", size=(3, 2), start=True, accepts="any",
         build=[["plank"], ["plank"], ["rope"], ["fabric"]], skill="carpentry", renown=60),
    dict(id="hut", label="Reed Hut", kind="home", size=(2, 2), start=True, beds=2, comfort=1,
         build=[["sticks"], ["sticks"], ["rushes"], ["rope"]], skill="carpentry", renown=10),

    # --- homes and the town ---
    dict(id="house", label="Tiled House", kind="home", size=(3, 2), beds=4, comfort=2,
         build=[["plank"], ["plank"], ["bricks"], ["bricks"], ["tiles"], ["tiles"]],
         skill="carpentry", renown=40),
    dict(id="courtyard", label="Courtyard House", kind="home", size=(4, 3), beds=6, comfort=3,
         build=[["plank"], ["plank"], ["bricks"], ["bricks"], ["bricks"], ["tiles"], ["tiles"],
                ["tiles"], ["dyed", "fabric"], ["decorated earthenware"]],
         skill="carpentry", renown=80),
    dict(id="teahouse", label="Teahouse", kind="drop", size=(3, 2), accepts="treat", comfort=1,
         build=[["plank"], ["plank"], ["tiles"], ["ceramic", "cup"], ["ceramic", "cup"]],
         skill="carpentry", renown=60,
         about="Folk spend a rest here with candy, sugar or malt: it lifts the spirits of all nearby."),
    dict(id="watchtower", label="Watch Tower", kind="tower", size=(1, 1),
         build=[["log"], ["log"], ["rope"], ["bamboo"]], skill="carpentry", renown=30,
         about="A toad or bullfrog on watch here drives herons off everything within 8 tiles."),
    dict(id="dike", label="Dike", kind="dike", size=(1, 1),
         build=[["stone"]], skill="stone_carving", renown=2,
         about="Keeps the rainy season's flood off the ground behind it."),
    dict(id="bridge", label="Bridge", kind="bridge", size=(1, 1),
         build=[["plank"], ["plank"]], skill="carpentry", renown=4),
    dict(id="road", label="Stone Road", kind="road", size=(1, 1),
         build=[["stone"]], skill="stone_carving", renown=1),

    # --- textiles ---
    dict(id="spinnery", label="Spinnery", kind="work", size=(3, 2), recipes=["thread"],
         lends=[["spool"], ["spinner"]], build=[["spinnery kit"]], skill="carpentry", renown=40),
    dict(id="loom_house", label="Loom House", kind="work", size=(3, 2), recipes=["fabric"],
         lends=[["loom"]], build=[["loom house kit"]], skill="carpentry", renown=50),
    dict(id="hemp_house", label="Hemp House", kind="work", size=(3, 2),
         recipes=["bast_fiber", "thread", "fabric", "rope", "sack"],
         lends=[["tub"], ["roller"], ["spool"]],
         build=[["plank"], ["plank"], ["rope"], ["bamboo"], ["tub"]], skill="carpentry", renown=40),
    dict(id="silk_house", label="Silkworm House", kind="work", size=(3, 2),
         recipes=["silkworm_cacoons", "silk_thread"],
         build=[["plank"], ["plank"], ["plank"], ["bamboo"], ["bamboo"], ["tiles"], ["basket"]],
         skill="carpentry", renown=80),
    dict(id="weavers_hut", label="Basket Weaver", kind="work", size=(2, 1),
         recipes=["basket", "sack", "strainer", "tile_bow"],
         build=[["bamboo"], ["bamboo"], ["sticks"]], skill="weaving", renown=20),

    # --- dyes ---
    dict(id="cake_press", label="Dye-Cake Press", kind="work", size=(2, 1),
         recipes=["safflower_seeds", "safflower_cakes", "scholartree_bud_cakes"],
         lends=[["club"]],
         build=[["log"], ["log"], ["stone"]], skill="carpentry", renown=20),
    dict(id="indigo_house", label="Indigo House", kind="work", size=(3, 2),
         recipes=["indigo", "seeth_water"], build=[["indigo house kit"]], skill="carpentry", renown=50),
    dict(id="dye_kitchen", label="Dye Kitchen", kind="work", size=(3, 2),
         recipes=["crimson_dye", "pink_dye", "wood_red_dye", "purple_dye", "canary_yellow_dye",
                  "golden_yellow_dye", "tea_brown_dye", "dark_green_dye", "bright_green_dye",
                  "light_green_dye", "deep_sky_blue_dye", "eggshell_blue_dye", "black_dye"],
         lends=[["cauldron"]],
         build=[["plank"], ["plank"], ["bricks"], ["metal", "pot"], ["tub"]], skill="carpentry", renown=60),
    dict(id="dye_house", label="Dye House", kind="work", size=(3, 2),
         recipes=["dyed_fabric", "royal_blue_dyed_fabric"], lends=[["tub"]],
         build=[["dye house kit"]], skill="carpentry", renown=50),

    # --- grain, food, sugar, oil ---
    dict(id="threshing_floor", label="Threshing Floor", kind="work", size=(3, 1),
         recipes=["whole_grain", "sesame_seeds"], lends=[["thresher"], ["barrel"]],
         build=[["stone"], ["stone"], ["stone"]], skill="stone_carving", renown=20),
    dict(id="mill", label="Mill", kind="work", size=(3, 2), recipes=["hulled_grain", "flour"],
         build=[["plank"], ["plank"], ["stone"], ["miller"]], skill="carpentry", renown=40),
    dict(id="water_mill", label="Water Mill", kind="work", size=(3, 2), recipes=["flour_powered"],
         need_water=True,
         build=[["plank"], ["plank"], ["plank"], ["wheel"], ["miller"], ["stone"]], skill="carpentry", renown=80),
    dict(id="oil_press", label="Oil Press", kind="work", size=(2, 2), recipes=["oil"],
         build=[["log"], ["log"], ["hard stone"], ["rope"]], skill="carpentry", renown=40),
    dict(id="sugar_house", label="Sugar House", kind="work", size=(3, 2),
         recipes=["sugar", "shaped_candy", "malt"], lends=[["pot"]],
         build=[["plank"], ["plank"], ["bricks"], ["bricks"], ["roll crusher"]], skill="carpentry", renown=60),

    # --- salt and chemistry ---
    dict(id="salt_pans", label="Salt Pans", kind="work", size=(3, 1), recipes=["sea_salt"],
         need_coast=True, build=[["stone"], ["stone"], ["clay"]], skill="stone_carving", renown=20),
    dict(id="boiling_house", label="Boiling House", kind="work", size=(3, 2),
         recipes=["well_salt", "green_vitriol"], lends=[["strong pan"], ["hammer"]],
         build=[["bricks"], ["bricks"], ["plank"], ["cauldron"]], skill="stone_carving", renown=50),
    dict(id="apothecary", label="Apothecary", kind="work", size=(2, 2),
         recipes=["ash_glaze", "palace_glaze", "rosin", "mortar", "paper"],
         lends=[["pot"], ["bag"]],
         build=[["plank"], ["plank"], ["tiles"], ["metal", "pot"]], skill="carpentry", renown=50),
    dict(id="lime_pit", label="Lime Pit", kind="work", size=(2, 1), recipes=["quicklime", "mortar"],
         build=[["stone"], ["stone"]], skill="stone_carving", renown=15),

    # --- fire: kilns, charcoal, ceramics ---
    dict(id="kiln", label="Kiln", kind="work", size=(2, 2), recipes=["lye", "quicklime", "coke", "charcoal"],
         build=[["kiln kit"]], skill="stone_carving", renown=40),
    dict(id="charcoal_mound", label="Charcoal Mound", kind="work", size=(2, 1),
         recipes=["charcoal", "pitch"], build=[["log"], ["clay"]], skill="firing", renown=10),
    dict(id="tile_kiln", label="Tile Kiln", kind="work", size=(3, 2),
         recipes=["clay_tiles", "bricks", "clay_palace_tiles", "clay_palace_bricks", "earthenware_funnel"],
         build=[["stone"], ["stone"], ["stone"], ["clay"], ["clay"], ["lime"]], skill="stone_carving", renown=40),
    dict(id="pottery", label="Pottery", kind="work", size=(3, 2),
         recipes=["ceramic_cup", "ceramic_pot_mold", "ceramic_sycee_mold", "porcelain_clay_paste",
                  "earthenware_funnel"],
         build=[["plank"], ["plank"], ["bricks"], ["potter's wheel"]], skill="carpentry", renown=50),
    dict(id="painters_studio", label="Painters' Studio", kind="work", size=(2, 2),
         recipes=["decorated_ceramic", "brush", "statue_schematics"],
         build=[["plank"], ["plank"], ["tiles"], ["paper"]], skill="carpentry", renown=60),

    # --- wood ---
    dict(id="carpenter", label="Carpenter's Yard", kind="work", size=(3, 2),
         recipes=["planks", "wooden_tub", "roller", "barrel", "tile_cylinder", "brick_frames",
                  "candy_mold", "huller", "winnower", "palace_tile_mold", "palace_brick_mold",
                  "potters_wheel", "mirror_pattern", "die_pattern", "cotton_gin", "spinning_wheel",
                  "waist_loom", "club"],
         lends=[["saw"], ["chisel"], ["hammer"]],
         build=[["plank"], ["plank"], ["log"], ["rope"], ["stone"]], skill="carpentry", renown=50),
    dict(id="wagonwright", label="Wagonwright", kind="work", size=(3, 2), recipes=["wagon_wheel", "wagon_kit"],
         lends=[["saw"], ["chisel"], ["hammer"]],
         build=[["plank"], ["plank"], ["plank"], ["log"], ["rope"]], skill="carpentry", renown=50),

    # --- metal ---
    dict(id="smelter", label="Smelter", kind="work", size=(3, 2),
         recipes=["copper_ingot", "tin_ingot", "silver_ingot", "pig_iron_ingot", "wrought_iron_ingot",
                  "steel_ingot", "bronze_ingot", "solder"],
         lends=[["forceps"], ["hammer"]],
         build=[["stone"], ["stone"], ["stone"], ["bricks"], ["bricks"], ["clay"]], skill="stone_carving", renown=60),
    dict(id="smithy", label="Smithy", kind="work", size=(3, 2),
         recipes=["knife", "metal_axe", "metal_hammer", "shovel", "sickle", "scythe", "forceps", "file",
                  "billhook", "flail", "needle", "wire", "saw", "nail", "metal_chisel", "pick",
                  "strong_pan", "primitive_tongs", "double_tongs"],
         lends=[["tongs"], ["hammer"], ["tub"]],
         build=[["plank"], ["plank"], ["stone"], ["stone"], ["anvil"]], skill="carpentry", renown=60),
    dict(id="foundry", label="Foundry", kind="work", size=(4, 2),
         recipes=["temple_bell", "metal_pot", "great_metal_statue", "large_mirror", "sycee", "metal_anvil",
                  "sand_mold", "die", "brazier"],
         lends=[["shovel"]],
         build=[["bricks"], ["bricks"], ["bricks"], ["bricks"], ["stone"], ["stone"], ["lime"], ["plank"]],
         skill="stone_carving", renown=100),

    # --- fields (planted; the crop is chosen) ---
    dict(id="paddy", label="Paddy", kind="field", size=(4, 3), need_water_near=True,
         recipes=["rice_stalks", "rice_stalks_irrigated", "hungry_rice_stalks", "lotus_blossoms", "rushes"],
         build=[["sticks"]], skill="harvesting", renown=10),
    dict(id="field", label="Dry Field", kind="field", size=(4, 3),
         recipes=["wheat_stalks", "barley_stalks", "dark_barley_stalks", "sorghum_stalks", "little_millet_stalks",
                  "sesame_stalks", "soybeans", "rapeseed", "pumpkin", "cotton_bolls", "safflower_blossoms",
                  "white_sugar_cane", "brown_sugar_cane"],
         build=[["sticks"]], skill="harvesting", renown=10),
    dict(id="fibre_field", label="Fibre Field", kind="field", size=(4, 3),
         recipes=["ramie_stalks", "hemp_stalks", "velvetleaf_stalks", "kudzu_stalks", "climbing_hempvine_stalks",
                  "indigofera_leaves", "pigweed_indigo_leaves", "woad_leaves", "knotweed_indigo_leaves"],
         build=[["sticks"]], skill="harvesting", renown=10),
    dict(id="grove", label="Grove", kind="field", size=(3, 3),
         recipes=["mulberry_leaves", "mulberry_sticks", "plums", "gallnuts", "scholartree_buds", "tung_nuts",
                  "pine_resin", "palm_leaves", "palm_stems", "willow_sticks", "elder_sticks", "juniper_sticks",
                  "rhododendron_sticks", "berberine_sticks", "smoke_tree_sticks", "bayberry_sticks"],
         build=[["sticks"], ["sticks"]], skill="harvesting", renown=20),
    dict(id="woodlot", label="Woodlot", kind="field", size=(3, 3),
         recipes=["pine_log", "hemlock_log", "oak_log", "elm_log", "jujube_log", "scholartree_log", "camphor_log",
                  "sandalwood_log", "paulownia_log", "sappanwood_log", "arrow_bamboo", "moso_bamboo"],
         build=[["sticks"], ["sticks"]], skill="harvesting", renown=20),
    dict(id="beehives", label="Beehives", kind="work", size=(2, 1), recipes=["beeswax"],
         build=[["plank"], ["basket"]], skill="carpentry", renown=20),

    # --- drops for the Works of Heaven ---
    dict(id="temple", label="Temple", kind="plinth", size=(4, 3), wants="temple_bell",
         build=[["plank"], ["plank"], ["stone"], ["stone"], ["tiles"], ["tiles"]], skill="carpentry", renown=80),
    dict(id="statue_plinth", label="Statue Plinth", kind="plinth", size=(3, 3), wants="great_metal_statue",
         build=[["marble"], ["marble"], ["marble"], ["mortar"]], skill="stone_carving", renown=80),
    dict(id="mirror_hall", label="Mirror Pavilion", kind="plinth", size=(3, 2), wants="large_mirror",
         build=[["plank"], ["plank"], ["tiles"], ["tiles"], ["dyed", "fabric"]], skill="carpentry", renown=80),
    dict(id="palace_gate", label="Palace Gate", kind="plinth", size=(4, 2), wants="clay_palace_tiles",
         count=4, build=[["clay_palace_bricks_any"], ["plank"], ["plank"], ["mortar"]], skill="stone_carving", renown=80),
    dict(id="court_barge", label="Court Barge", kind="plinth", size=(3, 2), wants="royal_blue_dyed_fabric",
         count=2, need_water=True, build=[["plank"], ["plank"], ["plank"], ["pitch"], ["rope"]], skill="carpentry", renown=80),
    dict(id="treasury", label="Treasury", kind="plinth", size=(3, 2), wants="sycee", count=6,
         build=[["bricks"], ["bricks"], ["tiles"], ["tiles"], ["metal", "ingot"]], skill="stone_carving", renown=80),
    dict(id="porcelain_tower", label="Porcelain Pagoda", kind="plinth", size=(2, 2), wants="decorated_ceramic",
         count=6, build=[["bricks"], ["bricks"], ["bricks"], ["porcelain"], ["mortar"]], skill="stone_carving", renown=80),
]

# Palace Gate is built from palace bricks: written as a plain tag list.
for s in SITES:
    if "build" in s:
        s["build"] = [["palace", "bricks"] if b == ["clay_palace_bricks_any"] else b for b in s["build"]]

# ---------------------------------------------------------------------------------------------
# Raw goods from wild ground (dug or gathered on the map, no field needed). Each raw good not in
# a field's recipes is here, with the terrain feature it comes from.
# ---------------------------------------------------------------------------------------------
WILD = {
    "red_clay": "clay_red", "yellow_clay": "clay_yellow", "blue_clay": "clay_blue",
    "white_clay": "clay_white", "black_clay": "clay_black", "purple_clay": "clay_purple",
    "copper_ore": "ore_copper", "tin_sand": "ore_tin", "iron_ore": "ore_iron",
    "silver_ore": "ore_silver", "pyrite": "ore_pyrite", "pyrolusite": "ore_pyrolusite",
    "coal": "seam_coal", "ochre": "ore_ochre", "green_vitriol_found": "ore_vitriol",
    "alum_found": "ore_alum",
    "granite": "rock_granite", "slate": "rock_slate", "sandstone": "rock_sandstone",
    "marble": "rock_marble", "basalt": "rock_basalt", "limestone": "rock_limestone",
    "oyster_lime": "beach_oyster", "sand": "beach_sand",
    # wild plants and trees (also plantable in groves and woodlots)
    "kudzu_stalks": "wild_kudzu", "climbing_hempvine_stalks": "wild_hempvine",
    "velvetleaf_stalks": "wild_velvetleaf", "rushes": "wild_rushes", "lotus_blossoms": "wild_lotus",
    "pine_log": "tree_pine", "hemlock_log": "tree_hemlock", "oak_log": "tree_oak",
    "elder_sticks": "wild_elder", "willow_sticks": "wild_willow", "arrow_bamboo": "wild_bamboo",
    "moso_bamboo": "wild_moso", "plums": "wild_plum", "gallnuts": "wild_gallnut",
    "palm_leaves": "wild_palm", "palm_stems": "wild_palm", "pine_resin": "tree_pine",
    "rhododendron_sticks": "wild_rhododendron",
}

# What you can't grow or dig: Monster Workshop gave these by trade; here a workshop makes them
# from nothing over time (bees, the lime pit's slaking).
FROM_NOTHING = {"beeswax", "mortar"}

# Starting buildings lend these as well; and goods to begin with (lying by the Hall).
START_GOODS = ["oak_log", "oak_log", "pine_log", "pine_log", "pine_log", "granite",
               "granite", "elder_sticks", "elder_sticks", "rushes", "plums", "plums", "plums", "plums",
               "pumpkin", "sickle", "shovel", "shovel", "pick", "pick", "knife", "knife", "metal_chisel", "metal_hammer", "bin_kit"]

FOOD = {"plums": 1, "pumpkin": 4, "whole_grain": 3, "hulled_grain": 4, "flour": 5, "flour_powered": 5,
        "soybeans": 2, "sugar": 2, "shaped_candy": 3, "malt": 2, "lotus_blossoms": 1, "sesame_seeds": 1}
TREATS = {"sugar", "shaped_candy", "malt"}


def load():
    g = json.load(open(os.path.join(ROOT, "data", "good_types.json")))["good_types"]
    m = json.load(open(os.path.join(ROOT, "data", "marsh_goods.json")))["good_types"]
    goods = g + m
    seen = set()
    for x in goods:
        assert x["id"] not in seen, x["id"]
        seen.add(x["id"])
    return goods


def varieties(goods):
    """variety name -> categories it belongs to."""
    v = {}
    for x in goods:
        var = x.get("variety")
        if var and var.get("name"):
            v.setdefault(var["name"], set()).update(var.get("of", []))
    return v


def carry_tags(goods, var_of):
    """Tags each good can carry in from its inputs (a fixed point over the recipes)."""
    by_id = {x["id"]: x for x in goods}
    carried = {x["id"]: set() for x in goods}

    def eff(x):
        return set(x["type_tags"]) | carried[x["id"]]

    changed = True
    while changed:
        changed = False
        for x in goods:
            reqs = x["input_goods_tags_required"]
            carry = x.get("input_goods_tags_carryover") or [[] for _ in reqs]
            for req, cats in zip(reqs, carry):
                cats = [c for c in cats if not c.startswith("+")]
                if not cats:
                    continue
                for y in goods:
                    if set(req) <= eff(y):
                        for t in eff(y):
                            if t in var_of and var_of[t] & set(cats):
                                if t not in carried[x["id"]]:
                                    carried[x["id"]].add(t)
                                    changed = True
    return carried


def matches(req, tags):
    return set(req) <= tags


def main():
    goods = load()
    by_id = {x["id"]: x for x in goods}
    var_of = varieties(goods)
    carried = carry_tags(goods, var_of)
    eff = {x["id"]: set(x["type_tags"]) | carried[x["id"]] for x in goods}
    errors = []

    # 1. every requirement matched by some good
    for x in goods:
        for req in x["input_goods_tags_required"] + x["tools_required_tags"]:
            if not any(matches(req, eff[y]) for y in eff):
                errors.append(f"{x['id']}: nothing matches {req}")
    for s in SITES:
        for req in s.get("build", []) + s.get("lends", []):
            if not any(matches(req, eff[y]) for y in eff):
                errors.append(f"site {s['id']}: nothing matches {req}")

    # 2. every good made somewhere
    made_at = {}
    for s in SITES:
        for r in s.get("recipes", []):
            if r not in by_id:
                errors.append(f"site {s['id']}: unknown recipe {r}")
            made_at.setdefault(r, []).append(s["id"])
    for x in goods:
        if x["id"] not in made_at and x["id"] not in WILD:
            errors.append(f"{x['id']}: made nowhere")
    for gid in WILD:
        if gid not in by_id:
            errors.append(f"wild: unknown good {gid}")

    # 3. reachability from the start
    have = set()          # goods that can exist
    built = {s["id"] for s in SITES if s.get("start")}
    site = {s["id"]: s for s in SITES}
    for gid in START_GOODS:
        have.add(gid)
    lends_of = lambda sid: site[sid].get("lends", [])

    def satisfied(req):
        return any(matches(req, eff[g]) for g in have)

    def tools_ok(x, sid):
        for t in x["tools_required_tags"]:
            if any(set(t) <= set(l) or set(l) >= set(t) for l in lends_of(sid)):
                continue
            if any(matches(t, set(l)) for l in lends_of(sid)):
                continue
            if not satisfied(t):
                return False
        return True

    changed = True
    rounds = 0
    while changed:
        changed = False
        rounds += 1
        for gid, wild in WILD.items():
            x = by_id[gid]
            if gid not in have and all(satisfied(t) for t in x["tools_required_tags"]):
                have.add(gid)
                changed = True
        for s in SITES:
            if s["id"] not in built and all(satisfied(b) for b in s.get("build", [])):
                built.add(s["id"])
                changed = True
            if s["id"] in built:
                for r in s.get("recipes", []):
                    x = by_id[r]
                    if r in have:
                        continue
                    if all(satisfied(q) for q in x["input_goods_tags_required"]) and tools_ok(x, s["id"]):
                        have.add(r)
                        changed = True
    for x in goods:
        if x["id"] not in have:
            errors.append(f"unreachable good: {x['id']}")
    for s in SITES:
        if s["id"] not in built:
            errors.append(f"unbuildable site: {s['id']}")

    if errors:
        print("\n".join(errors))
        sys.exit(1)

    write_rust(goods, by_id, eff, var_of, made_at)
    print(f"ok: {len(goods)} goods, {len(SITES)} sites, reachable in {rounds} rounds")


# ---------------------------------------------------------------------------------------------
SKILLS = json.load(open(os.path.join(ROOT, "data", "skills.json")))
APPLIED = SKILLS["applied_skills"] + ["stone_carving"] if "stone_carving" not in SKILLS["applied_skills"] else SKILLS["applied_skills"]
TRANSFER = SKILLS["transferable_skills"]


def rs_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def write_rust(goods, by_id, eff, var_of, made_at):
    tags = sorted({t for x in goods for t in x["type_tags"]} |
                  {t for x in goods for r in x["input_goods_tags_required"] + x["tools_required_tags"] for t in r} |
                  {t for s in SITES for r in s.get("build", []) + s.get("lends", []) for t in r} |
                  set(var_of.keys()) | {c for v in var_of.values() for c in v} |
                  {c.lstrip("+") for x in goods for cs in (x.get("input_goods_tags_carryover") or []) for c in cs})
    tid = {t: i for i, t in enumerate(tags)}
    gidx = {x["id"]: i for i, x in enumerate(goods)}
    sidx = {s["id"]: i for i, s in enumerate(SITES)}
    skills = list(dict.fromkeys(APPLIED + [x["primary_applied_skill"] for x in goods] +
                                [s for x in goods for s in x["secondary_applied_skills"] + x.get("destabilizer_skills", [])] +
                                [s["skill"] for s in SITES if "skill" in s]))
    skid = {s: i for i, s in enumerate(skills)}

    def tl(req):
        return "&[" + ",".join(str(tid[t]) for t in req) + "]"

    out = []
    w = out.append
    w("// @generated by tools/gen_data.py from data/*.json. Do not edit by hand.\n")
    w("#![allow(clippy::all)]\n")
    w("use crate::defs::*;\n\n")
    w(f"pub const TAGS: [&str; {len(tags)}] = [" + ",".join(rs_str(t) for t in tags) + "];\n")
    w(f"pub const SKILLS: [&str; {len(skills)}] = [" + ",".join(rs_str(s) for s in skills) + "];\n")
    w(f"pub const TRANSFER: [&str; {len(TRANSFER)}] = [" + ",".join(rs_str(s) for s in TRANSFER) + "];\n")
    # variety tag -> category tags
    w("pub const VARIETY_OF: &[(u16, &[u16])] = &[" +
      ",".join(f"({tid[v]},&[{','.join(str(tid[c]) for c in sorted(cs))}])" for v, cs in sorted(var_of.items())) + "];\n")
    w(f"pub const GOODS: [GoodDef; {len(goods)}] = [\n")
    for x in goods:
        reqs = x["input_goods_tags_required"]
        carry = x.get("input_goods_tags_carryover") or [[] for _ in reqs]
        carry = [[c.lstrip("+") for c in cs] for cs in carry]
        size = x.get("size") or [1, 1]
        wild = WILD.get(x["id"], "")
        var = (x.get("variety") or {}).get("name") or ""
        w("  GoodDef{" +
          f"id:{rs_str(x['id'])},name:{rs_str(x['name'])},tags:{tl(x['type_tags'])}," +
          f"ins:&[{','.join(tl(r) for r in reqs)}],carry:&[{','.join(tl(c) for c in carry)}]," +
          f"tools:&[{','.join(tl(r) for r in x['tools_required_tags'])}],tool_w:&[{','.join(str(v) for v in x['tools_weights'])}]," +
          f"workshop:{'true' if x['requires_workshop'] else 'false'},time:{x['production_time']}," +
          f"qty:{x.get('quantity', 1) or 1},fixed:{'true' if x.get('is_fixed_quantity', True) else 'false'}," +
          f"quality:{'true' if x.get('has_quality', True) else 'false'}," +
          f"skill:{skid[x['primary_applied_skill']]},sec:&[{','.join(str(skid[s]) for s in x['secondary_applied_skills'])}]," +
          f"destab:&[{','.join(str(skid[s]) for s in x.get('destabilizer_skills', []))}]," +
          f"transfer:&[{','.join(str(TRANSFER.index(t)) for t in x['transferable_skills'] if t in TRANSFER)}]," +
          f"diff:{x['difficulty_rating']},ability:{x['relevant_ability_score']}," +
          f"value:{x.get('raw_material_base_value') or 0},density:{x.get('raw_material_density') or 0}," +
          f"rarity:{x.get('raw_material_rarity') or 0},volume10:{int(round((x.get('storage_volume') or 1) * 10))}," +
          f"shares:{x['value_added_shares']},big:{'true' if size == [2, 2] else 'false'}," +
          f"variety:{tid[var] if var else 'NO_TAG'},wild:{rs_str(wild)}," +
          f"food:{FOOD.get(x['id'], 0)},treat:{'true' if x['id'] in TREATS else 'false'}," +
          f"from_nothing:{'true' if x['id'] in FROM_NOTHING else 'false'}" + "},\n")
    w("];\n")
    w(f"pub const SITES: [SiteDef; {len(SITES)}] = [\n")
    for s in SITES:
        sz = s["size"]
        w("  SiteDef{" +
          f"id:{rs_str(s['id'])},label:{rs_str(s['label'])},kind:SiteKind::{s['kind'].capitalize()}," +
          f"w:{sz[0]},h:{sz[1]},start:{'true' if s.get('start') else 'false'}," +
          f"recipes:&[{','.join(str(gidx[r]) for r in s.get('recipes', []))}]," +
          f"lends:&[{','.join(tl(r) for r in s.get('lends', []))}]," +
          f"build:&[{','.join(tl(r) for r in s.get('build', []))}]," +
          f"skill:{skid.get(s.get('skill', 'carpentry'))},renown:{s.get('renown', 0)}," +
          f"slots:{s.get('slots', 0)},beds:{s.get('beds', 0)},comfort:{s.get('comfort', 0)}," +
          f"accepts:{rs_str(s.get('accepts', ''))},wants:{gidx[s['wants']] if 'wants' in s else 'NO_GOOD'}," +
          f"count:{s.get('count', 1)},need_water:{'true' if s.get('need_water') or s.get('need_water_near') else 'false'}," +
          f"need_coast:{'true' if s.get('need_coast') else 'false'}" + "},\n")
    w("];\n")
    w("pub const START_GOODS: &[u16] = &[" + ",".join(str(gidx[g]) for g in START_GOODS) + "];\n")
    path = os.path.join(ROOT, "src", "gen.rs")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write("".join(out))


if __name__ == "__main__":
    main()
