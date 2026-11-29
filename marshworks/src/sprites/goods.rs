//! Goods: one 8 x 8 character grid per shape (hulled to 10 x 10), coloured by material. Letters
//! `a b c` are material A (dark, mid, light), `x y z` material B; the rest are fixed colours.
use super::kit::*;
use crate::art::*;
use crate::defs::*;

const KEY: &[(char, u8)] = &[
    ('k', INK), ('w', EYE), ('W', WALL2), ('G', WALL1), ('g', WALL0), ('r', RED1), ('R', RED2),
    ('o', GOLDYEL), ('O', ROOFY2), ('s', STONE1), ('S', STONE2), ('t', STONE0), ('i', IRON0),
    ('I', IRON1), ('h', THATCH0), ('H', THATCH1), ('n', WOOD0), ('N', WOOD1), ('u', WOOD2),
    ('U', WOOD3), ('e', PAPER0), ('E', PAPER1), ('f', LEAF1), ('F', LEAF2), ('q', LEAF0),
    ('p', PORC), ('j', JADE1), ('J', JADE2), ('K', COAL), ('T', TEABROWN), ('B', BRONZE1),
    ('v', SKYBLUE), ('V', EGGBLUE), ('Y', CANARY), ('L', SALT), ('D', DKGREEN), ('C', COPPER1),
    ('Q', BRICK0), ('P', PURPLE), ('m', PINK), ('M', CRIMSON), ('l', LANTERN1), ('Z', LANTERN0),
    ('X', BLACKDYE), ('A', AXO2),
];

type Rows = [&'static str; 8];

fn paint(rows: &Rows, a: Ramp, b: Ramp) -> Sprite {
    let mut key: Vec<(char, u8)> = KEY.to_vec();
    key.extend_from_slice(&[('a', a.d), ('b', a.m), ('c', a.l), ('x', b.d), ('y', b.m), ('z', b.l)]);
    grid(rows, &key).outlined()
}

// ---- the shapes ---------------------------------------------------------------------------------

const LOG: Rows = [
    "........",
    "........",
    ".nnnnnc.",
    "nbbabcbc",
    "nbbbbcac",
    "naabbcbc",
    ".nnnnnc.",
    "........",
];
const STICKS: Rows = [
    "........",
    "..b....c",
    "bbbbHbbb",
    ".aaaHaab",
    "bbbbHbb.",
    "c.aaHaaa",
    "........",
    "........",
];
const BAMBOO_S: Rows = [
    "......F.",
    ".....Ff.",
    "cbbacbba",
    "bbbabbba",
    "cbbacbba",
    "bbbabbba",
    "........",
    "........",
];
const PLANKS: Rows = [
    "........",
    "..cccccc",
    "..abbbbb",
    "cccccc..",
    "abbbbb..",
    "..cccccc",
    "..abbbbb",
    "........",
];
const STALKS: Rows = [
    "........",
    ".....fF.",
    "bcbcHbcf",
    "cbcbHcbF",
    "bcbcHbcf",
    "ababHabF",
    "......f.",
    "........",
];
const SHEAF: Rows = [
    ".c.c.c..",
    "cbcbcbc.",
    ".bcbcb..",
    "..yzy...",
    "..HHH...",
    "..yzy...",
    ".yzxzy..",
    "yx...xy.",
];
const BOLLS: Rows = [
    "........",
    "..ww....",
    ".wwwG.ww",
    ".wGwnwwG",
    "..nwwwGw",
    ".wwGnGG.",
    ".GGG.n..",
    "........",
];
const HANK: Rows = [
    "...HH...",
    "..hHHh..",
    "..bccb..",
    ".bcbbcb.",
    ".bcbcbb.",
    "bcbbcbcb",
    "cbcbbcbc",
    "b.b..b.b",
];
const SLIVER: Rows = [
    "........",
    "........",
    ".cccccc.",
    "cbccbccb",
    "bcbbcbbc",
    ".bbbbbb.",
    "........",
    "........",
];
const BALL: Rows = [
    "........",
    "..ccbb..",
    ".cbcabb.",
    "cbcbabab",
    "bcbabab.",
    ".babaab.",
    "..aaa.bb",
    ".......b",
];
const ROPE: Rows = [
    "........",
    "..ccbb..",
    ".cbaabb.",
    "cbcbbabb",
    "bbab.bab",
    "babcbbab",
    ".bbaabb.",
    "..aabba.",
];
const BOLT: Rows = [
    "........",
    "........",
    ".bcccccc",
    "bcbbbbbb",
    "bacbbbbb",
    "bcbbbbbb",
    ".baaaabb",
    "......ba",
];
const COCOONS: Rows = [
    "........",
    ".EEe....",
    "EEEee.Ee",
    ".eee.EEe",
    "..EEe.e.",
    ".EEEee..",
    "..eee...",
    "........",
];
const LEAVES: Rows = [
    "........",
    ".....cb.",
    "..ccbba.",
    ".cbcbba.",
    "cbbcba..",
    "bbbab.c.",
    ".a.acbb.",
    "..ab.ba.",
];
const FAN: Rows = [
    "c.b.c.b.",
    "bcbcbcb.",
    ".bcbcb..",
    "..bcb...",
    "...a....",
    "...a....",
    "..a.....",
    "........",
];
const SPRIG: Rows = [
    "...cb...",
    "..cbbv..",
    ".cb.vbc.",
    "cbbvbcbb",
    ".bvbbab.",
    "..bab...",
    "...a....",
    "...a....",
];
const FLOWER: Rows = [
    "........",
    ".R.o....",
    "RoRoR.oR",
    ".RoRooRo",
    ".fqf.RoR",
    ".qfq.fqf",
    "..q..qf.",
    "........",
];
const LOTUS: Rows = [
    "...m....",
    "..mAm...",
    ".mAmAm..",
    "mAmAmAm.",
    ".mAAAm..",
    "qfffffq.",
    "fqfffqff",
    ".qqqqq..",
];
const CAKES: Rows = [
    "........",
    "..cccc..",
    ".cbbbbc.",
    ".abbbba.",
    "cccaaccc",
    "cbbbbbbb",
    "abbbbbba",
    ".aaaaaa.",
];
const BUDS: Rows = [
    "........",
    ".c.c....",
    "cbcbc.c.",
    ".b.b.cbc",
    "..u.u.b.",
    "...uu.u.",
    "...u.u..",
    "....u...",
];
const PLUMS: Rows = [
    "....fq..",
    "...nF...",
    ".cb.n...",
    "cbbb.cb.",
    "bbbacbba",
    ".aacbbba",
    "...bbba.",
    "....aa..",
];
const NUTS: Rows = [
    "........",
    "..cb....",
    ".cbab.cb",
    ".babacbb",
    "cb.abbab",
    "bba.aab.",
    ".aa.....",
    "........",
];
const SEEDS: Rows = [
    "........",
    "........",
    "...b.c..",
    "..cbabc.",
    ".bcbcbab",
    "cbabcbab",
    "babababa",
    "........",
];
const BEANS: Rows = [
    "........",
    ".qff....",
    "qfcfcf..",
    ".qqfff.c",
    "...qq.cb",
    "..cb.cbb",
    ".cbbcbba",
    ".abaabb.",
];
const PUMPKIN: Rows = [
    "....qf..",
    "...nq...",
    ".cbbnbb.",
    "cbcbbcbb",
    "bcbbcbba",
    "bcbbcbba",
    ".abaaba.",
    "........",
];
const CANE: Rows = [
    "Ff....fF",
    ".Ff.fF..",
    "..cbcb..",
    "..abab..",
    "..cbcb..",
    "..bcbc..",
    "..abab..",
    "..cbcb..",
];
const HEAP: Rows = [
    "........",
    "........",
    "...cc...",
    "..cbbc..",
    ".cbbbbc.",
    "cbbabbbb",
    "bbbbbabb",
    "aaaaaaaa",
];
const GRAIN_HEAP: Rows = [
    "........",
    "........",
    "...cb...",
    "..cbcb..",
    ".cbcbcb.",
    "cbcbabcb",
    "bcbabcba",
    "aaaaaaaa",
];
const MALT: Rows = [
    "........",
    "..F..F..",
    "..fcFb..",
    ".cbFbcf.",
    ".cbcbcb.",
    "cbcbabcb",
    "bcbabcba",
    "aaaaaaaa",
];
const SACK: Rows = [
    "..yzzy..",
    ".yzyzyy.",
    "..hHHh..",
    ".hHHHHh.",
    ".HHHHHHh",
    "hHHHHHHh",
    "hHHHHhyz",
    ".hhhhyzy",
];
const FLOUR: Rows = [
    "...GG...",
    "...WW...",
    "..GWWG..",
    ".GWWWWG.",
    ".WWrrWWG",
    "GWWrrWWG",
    "GWWWWWWG",
    ".GGGGGG.",
];
const EMPTY_SACK: Rows = [
    "........",
    "........",
    ".hHHHHh.",
    "hHHHHHHh",
    "hHhHHHHh",
    ".hHHhHH.",
    "..hhhhh.",
    "........",
];
const JAR: Rows = [
    "........",
    "..nNNn..",
    ".NbbbcN.",
    ".nNNNNn.",
    "nbbbbcbn",
    "nbbbbbbn",
    ".nbbbbn.",
    "..nnnn..",
];
const BUCKET: Rows = [
    "........",
    ".n....n.",
    "..n..n..",
    "NNNNNNNN",
    "Ncbbcbbu",
    "NuuuuuuN",
    "NuNuuNuN",
    ".NNNNNN.",
];
const CRYSTALS: Rows = [
    "........",
    "....c...",
    "..c.bc..",
    ".cbcbbc.",
    ".bbabca.",
    "eebabbae",
    "EeeeeeeE",
    ".eeeeee.",
];
const CRYSTAL_ROCK: Rows = [
    "........",
    "...c....",
    "..cbt.c.",
    ".sbatcb.",
    "sSsbsba.",
    "SssstSst",
    "ssttsstt",
    ".tttttt.",
];
const CLAY: Rows = [
    "........",
    "........",
    "..cccb..",
    ".cbbbbb.",
    "cbwbbabb",
    "bbbbbbba",
    "abbabbba",
    ".aaaaaa.",
];
const STONE: Rows = [
    "........",
    "...cc...",
    "..cccb..",
    ".ccbbbc.",
    "cccbbbba",
    "bbbbbbaa",
    "bbbbbaaa",
    ".aaaaaa.",
];
const SLATE: Rows = [
    "........",
    "........",
    "..cccccc",
    ".cbbbbba",
    "cccccca.",
    "bbbbbba.",
    "ccccca..",
    "aaaaa...",
];
const ORE_S: Rows = [
    "........",
    "...cb...",
    "..cyab..",
    ".cbbbzb.",
    "cbzbbbaa",
    "bbbbybba",
    "bybbbaza",
    ".aaaaaa.",
];
const COAL_: Rows = [
    "........",
    "........",
    "...Ki...",
    "..KIKK..",
    ".KiKKIK.",
    "KKKiKKiK",
    "KIKKKKKK",
    "KKKKKKKK",
];
const COKE: Rows = [
    "........",
    "........",
    "...Ii...",
    "..IiKI..",
    ".IiIiKI.",
    "iIKiIiKi",
    "IiiKIiIi",
    "iiiiiiii",
];
const CHARCOAL: Rows = [
    "........",
    "........",
    "KKKKKKi.",
    "KiKKKiIi",
    "KKKKKKiK",
    "KKKiKKIi",
    ".KKKKKi.",
    "........",
];
const SALT_BLOCK: Rows = [
    "........",
    "........",
    "..wwwwL.",
    ".wLLLLLG",
    "wLLwLLGG",
    "LLLLLLGG",
    "GLLLLLGg",
    ".GGGGGg.",
];
const SUGAR_CONE: Rows = [
    "...c....",
    "...cb...",
    "..cbb...",
    "..cbbb..",
    ".cbbbba.",
    ".cbbbba.",
    "eeeeeeee",
    ".EEEEEE.",
];
const CANDY: Rows = [
    "........",
    ".RR..YY.",
    "RWRR.YoY",
    "RRWR.oYo",
    ".RR...o.",
    "..u.jj..",
    "..ujJjj.",
    "..u.jj..",
];
const TILES: Rows = [
    "........",
    "..cbcbcb",
    ".cbcbcba",
    "cbcbcbaa",
    "bababaa.",
    "cbcbcba.",
    "bababa..",
    "aaaaaa..",
];
const BRICKS: Rows = [
    "........",
    "..cccccc",
    ".cbbbabb",
    "cccccacb",
    "babbbbab",
    "aaaaaacb",
    "bbbabbba",
    "aaaaaaaa",
];
const CUP: Rows = [
    "........",
    "........",
    ".cccccc.",
    ".baaaab.",
    ".cbbbbb.",
    "..cbbb..",
    "...ba...",
    "..abba..",
];
const VASE: Rows = [
    "...WW...",
    "..pWWp..",
    "...WW...",
    "..WpWW..",
    ".WpWpWG.",
    ".WWpWpG.",
    "..WpWG..",
    "..pppp..",
];
const BELL: Rows = [
    "...aa...",
    "..cbba..",
    "..cbba..",
    ".cbbbba.",
    ".cbabba.",
    "cbbbbbba",
    "aaaaaaaa",
    "...bb...",
];
const POT: Rows = [
    "........",
    "a......a",
    "abbbbbba",
    "kkkkkkkk",
    "cbbbbbba",
    "cbbbbbba",
    ".cbbbba.",
    "..a..a..",
];
const MOLD: Rows = [
    "........",
    "........",
    "cccccccc",
    "cbaaaabb",
    "cbakkabb",
    "cbaaaabb",
    "bbbbbbba",
    "aaaaaaaa",
];
const STATUE: Rows = [
    "...cb...",
    "...ba...",
    "..cbba..",
    ".cbbbba.",
    "..cbba..",
    "..b..a..",
    ".ssssss.",
    "tttttttt",
];
const MIRROR: Rows = [
    "..aaaa..",
    ".awwzya.",
    "awzzyyba",
    "azyyyyba",
    "ayyyybba",
    ".abbbba.",
    "..aNNa..",
    "..NnnN..",
];
const SYCEE: Rows = [
    "........",
    "...cc...",
    "c..cb..c",
    "bccbbccb",
    "bbbbbbbb",
    ".bbbbba.",
    "..aaaa..",
    "........",
];
const ANVIL: Rows = [
    "........",
    "ccccccc.",
    ".bbbbbbc",
    "..abba..",
    "..abba..",
    ".cbbbba.",
    "abbbbbba",
    "aaaaaaaa",
];
const PATTERN: Rows = [
    "........",
    "..cccc..",
    ".cbbbbc.",
    "cbb..bbc",
    "cb....ba",
    "cbb..bba",
    ".abbbba.",
    "..aaaa..",
];
const DIE_PATTERN: Rows = [
    "........",
    "ccccccc.",
    "cbbbbba.",
    "cb.b.ba.",
    "cbbbbba.",
    "cb.b.ba.",
    "cbbbbba.",
    "aaaaaaa.",
];
const KNIFE: Rows = [
    "........",
    "......cw",
    ".....cbc",
    "....cbb.",
    "...cba..",
    "..zy....",
    ".zy.....",
    "yx......",
];
const AXE: Rows = [
    "...cbb..",
    "..cbbbb.",
    "..cbybb.",
    "...zx...",
    "...yx...",
    "..zy....",
    "..yx....",
    ".yx.....",
];
const HAMMER: Rows = [
    "........",
    ".cbbbba.",
    ".cbbbba.",
    "...zy...",
    "...zy...",
    "...yx...",
    "...yx...",
    "...yx...",
];
const FLAIL: Rows = [
    "c.......",
    "bc......",
    ".bc.....",
    "..ba....",
    "...H....",
    "...zy...",
    "....zy..",
    ".....zy.",
];
const FILE: Rows = [
    "......cb",
    ".....cab",
    "....cab.",
    "...cab..",
    "..cab...",
    "..yx....",
    ".yx.....",
    "yx......",
];
const NEEDLE: Rows = [
    ".......c",
    "......cb",
    ".....cb.",
    "....cb..",
    "...cb...",
    "..cb....",
    ".c.a....",
    "cba.....",
];
const WIRE: Rows = [
    "........",
    "..cbbc..",
    ".ba..ab.",
    "cb.cb.bc",
    "bc.ba.cb",
    ".ab..ba.",
    "..abba..",
    "......bc",
];
const SAW: Rows = [
    "........",
    "........",
    "yz......",
    "xyccccc.",
    "xybbbbbb",
    "yzbababa",
    "...a.a.a",
    "........",
];
const NAIL: Rows = [
    "........",
    "ccc.ccc.",
    ".b...b..",
    ".b...b..",
    ".b..ccc.",
    ".b...b..",
    ".a...b..",
    ".....a..",
];
const DIE: Rows = [
    "........",
    "..cccc..",
    ".cbbbbc.",
    ".bkbbkb.",
    ".bbbbbb.",
    ".bkbbkb.",
    ".abbbba.",
    "..aaaa..",
];
const CHISEL: Rows = [
    ".......c",
    "......cb",
    ".....cb.",
    "....cb..",
    "...zy...",
    "..zyx...",
    ".zyx....",
    ".yx.....",
];
const PICK: Rows = [
    "..cbbbc.",
    ".cb.y.bc",
    "c...y..b",
    "....y...",
    "....yx..",
    "....yx..",
    "....yx..",
    "....yx..",
];
const SHOVEL: Rows = [
    "......zy",
    ".....zy.",
    "....zy..",
    "...zy...",
    ".cbb....",
    "cbbba...",
    "cbbba...",
    ".ba.....",
];
const TONGS: Rows = [
    "c.......",
    "bc......",
    ".bc..c..",
    "..bccb..",
    "...cb...",
    "..bab...",
    ".ba..a..",
    "ba....a.",
];
const FORCEPS: Rows = [
    ".c......",
    "cb......",
    ".bc.....",
    "..bcc...",
    "..cbbb..",
    "....b.b.",
    "...b...b",
    "..b.....",
];
const BASKET: Rows = [
    "...bb...",
    "..b..b..",
    ".cbcbcbc",
    ".bcbcbcb",
    ".cbcbcbc",
    "..bcbcb.",
    "..abbba.",
    "........",
];
const SICKLE: Rows = [
    "...cbb..",
    ".......b",
    ".......b",
    "......cb",
    "...cbb..",
    "..zy....",
    ".zy.....",
    "yx......",
];
const SCYTHE: Rows = [
    "cbbbbb..",
    ".abbbbyz",
    "......y.",
    ".....y..",
    ".....y..",
    "....y...",
    "...yx...",
    "...y....",
];
const BILLHOOK: Rows = [
    "....cb..",
    "....cbb.",
    "....cb.b",
    "....cb.b",
    "...zyb..",
    "...zy...",
    "...yx...",
    "...yx...",
];
const PAN: Rows = [
    "........",
    "........",
    "........",
    "cccccc..",
    "abbbbbbb",
    ".abbbba.",
    "..aaaa..",
    "........",
];
const GIN: Rows = [
    "........",
    ".cbbbbc.",
    ".bwwwwb.",
    ".bbbbbb.",
    ".bwwwwb.",
    "cbbbbbbc",
    "b.b..b.b",
    "a.a..a.a",
];
const BOW: Rows = [
    "y.......",
    "zy......",
    "y.y.....",
    "y..y....",
    "y...y...",
    "y..y....",
    "zy......",
    "y.......",
];
const SPIN_WHEEL: Rows = [
    "..bbb...",
    ".b.c.b..",
    "b.ccc.b.",
    "b.cac.bw",
    ".b.c.bw.",
    "..bbbw..",
    "..a..a..",
    ".aaaaaa.",
];
const SPOOL: Rows = [
    "........",
    ".cccccc.",
    "..wWWw..",
    "..WwwW..",
    "..wWWw..",
    "..WwwW..",
    ".bbbbbb.",
    "........",
];
const LOOM: Rows = [
    "c......c",
    "bbbbbbbb",
    "b.wywy.b",
    "b.ywyw.b",
    "b.wywy.b",
    "bbbbbbbb",
    "a......a",
    "a......a",
];
const TUB: Rows = [
    "........",
    "........",
    "cbcbcbcb",
    "vVvvvVva",
    "bHbbbHba",
    "bHbbbHba",
    ".bbbbba.",
    "..aaaa..",
];
const KIT: Rows = [
    "........",
    "cccccccc",
    "bHbbbbHb",
    "bHb..bHb",
    "HHH..HHH",
    "bHb..bHb",
    "bHbbbbHb",
    "aaaaaaaa",
];
const WHEEL: Rows = [
    "..bbbb..",
    ".bc.c.b.",
    "b..cc..b",
    "bccaacca",
    "b..cc..a",
    ".bc.c.a.",
    "..baaa..",
    "........",
];
const WAX: Rows = [
    "........",
    "...YY...",
    "..YooY..",
    ".YoYoBo.",
    ".oYoBoB.",
    ".BoBoBB.",
    "..BBBB..",
    "........",
];
const INGOT: Rows = [
    "........",
    "........",
    "..cccccc",
    ".cwccccb",
    ".bbbbbba",
    "abbbbbba",
    "aaaaaaa.",
    "........",
];
const PIG_IRON: Rows = [
    "........",
    "........",
    ".c.b.cb.",
    "cbcbbbbb",
    "bbbbbabb",
    "abbbbbba",
    ".aaaaaa.",
    "........",
];
const SOLDER: Rows = [
    "........",
    ".....cb.",
    "....cba.",
    "...cba..",
    "..cba...",
    ".cba....",
    "cba.....",
    "ba......",
];
const OYSTER: Rows = [
    "........",
    ".GWWG...",
    "GWgWWG..",
    "gWWgWG..",
    ".gGG.GWG",
    "....GWgW",
    "...gWWWG",
    "....ggg.",
];
const RESIN: Rows = [
    "........",
    "...O....",
    "..Oo....",
    ".OoBo.O.",
    ".oBoB.o.",
    "..BBB.B.",
    "........",
    "........",
];
const ROSIN: Rows = [
    "........",
    "........",
    "..OO.O..",
    ".OooBoO.",
    "OoBoBoBo",
    "oBBoBBoB",
    ".BBBBBB.",
    "........",
];
const PITCH: Rows = [
    "........",
    "..nNNn..",
    ".NKIKKN.",
    ".nNNNNn.",
    "nNNNNNNn",
    "nKNNNNNn",
    ".nKNNNn.",
    "..nnnn..",
];
const ROLLER: Rows = [
    "........",
    "........",
    "a.cccc.c",
    "abbbbbbb",
    "abaaaaab",
    "a.bbbb.a",
    "........",
    "........",
];
const BARREL: Rows = [
    "..cbbb..",
    ".bccbbb.",
    ".iiiiii.",
    "bcbbbbba",
    "bcbbbbba",
    ".iiiiii.",
    ".bcbbba.",
    "..aaaa..",
];
const CYLINDER: Rows = [
    "........",
    "..cccc..",
    ".cbbbbb.",
    ".cbbbba.",
    ".cbbbba.",
    ".cbbbba.",
    ".cbbbba.",
    "..aaaa..",
];
const FRAMES: Rows = [
    "........",
    "cccccccc",
    "c..c..cb",
    "c..c..cb",
    "cccccccb",
    "c..c..cb",
    "c..c..cb",
    "bbbbbbbb",
];
const CLUB: Rows = [
    "......cb",
    ".....cbb",
    "....cbba",
    "...cbba.",
    "..cba...",
    ".cb.....",
    "cb......",
    "a.......",
];
const FUNNEL: Rows = [
    "........",
    "cccccccc",
    "cbbbbbba",
    ".cbbbba.",
    "..cbba..",
    "...ba...",
    "...ba...",
    "...a....",
];
const HULLER: Rows = [
    "...ca...",
    "..cbba..",
    "cccccccc",
    "cbbbbbba",
    ".cbbbba.",
    ".cbbbba.",
    ".cbbbba.",
    ".aa..aa.",
];
const WINNOWER: Rows = [
    "...cba..",
    "...b.a..",
    "cccccc..",
    "cbbbbbcb",
    "cbabab.b",
    "cbbbbbba",
    ".a...a..",
    ".a...a..",
];
const MILLSTONES: Rows = [
    "...ab...",
    ".cccccc.",
    "cbbbbbba",
    "aaaaaaaa",
    ".cccccc.",
    "cbbbbbba",
    "abbbbbba",
    ".aaaaaa.",
];
const ROLL_CRUSHER: Rows = [
    "........",
    "y......y",
    "yccccccy",
    "ybbbbbby",
    "ycccccay",
    "ybbbbbby",
    "y......y",
    "x......x",
];
const POTTER_WHEEL: Rows = [
    "...WW...",
    "..WWWW..",
    ".cccccc.",
    "abbbbbba",
    "...yx...",
    "...yx...",
    ".zyyyyx.",
    "xxxxxxxx",
];
const STRAINER: Rows = [
    "........",
    "..cbcb..",
    ".cb.b.b.",
    "c.b.b.ba",
    "bb.b.bba",
    ".abbbba.",
    "......ba",
    ".......a",
];
const BRUSH: Rows = [
    ".......c",
    "......cb",
    ".....cb.",
    "....cb..",
    "...cb...",
    "..XX....",
    ".XXX....",
    "XX......",
];
const BRAZIER: Rows = [
    "...Z.l..",
    "..lZlZ..",
    ".lZRZlZ.",
    "cbbbbbba",
    ".bbbbba.",
    "..abba..",
    ".a....a.",
    "a......a",
];
const PAPER: Rows = [
    "........",
    "...EEEEE",
    "..EEEEEe",
    ".EEEEEee",
    "EEEEEee.",
    "eeeeeee.",
    "eeeeee..",
    "........",
];
const SCHEMATIC: Rows = [
    "nn......",
    "nEEEEEEn",
    "nEEvEEEn",
    "nEvvvEEn",
    "nEEvEEEn",
    "nEvEvEEn",
    "nEEEEEEn",
    "......nn",
];
const RUSHES: Rows = [
    "c.....c.",
    "b.c..cb.",
    ".bb.bb.c",
    ".b.bb.cb",
    "..HHHH..",
    ".bbab.b.",
    "b.ab.b.b",
    "a..a..a.",
];
const MORTAR: Rows = [
    "........",
    "...G....",
    ".GWWGG..",
    "GWWGWGG.",
    "nnnnnnnn",
    "nNNNNNNn",
    "nNNNNNNn",
    ".nnnnnn.",
];

/// The materials of a good: its own variety, else the first carried variety of a category.
fn mat(g: &GoodDef, carried: &[u16], cat: &str, or: Ramp) -> Ramp {
    if g.variety != NO_TAG && is_cat(g.variety, cat) {
        if let Some(r) = variety_ramp(g.variety) {
            return r;
        }
    }
    find(carried, cat).unwrap_or(or)
}

fn own(g: &GoodDef, or: Ramp) -> Ramp {
    if g.variety != NO_TAG {
        variety_ramp(g.variety).unwrap_or(or)
    } else {
        or
    }
}

const AMBER: Ramp = r(BRONZE0, GOLDYEL, CANARY);
const BRONZE: Ramp = r(BRONZE0, BRONZE1, ROOFY2);
const SILVER: Ramp = r(STEEL, SILVER0, SILVER1);
const STRAW: Ramp = r(THATCH0, THATCH1, PAPER0);
const SANDY: Ramp = r(THATCH1, PAPER0, PAPER1);
const WHITE: Ramp = r(WALL1, SALT, EYE);

pub fn good_icon(gi: u16, carried: &[u16]) -> Sprite {
    let Some(g) = GOODS.get(gi as usize) else {
        return paint(&STONE, GREYSTONE, GREYSTONE);
    };
    let metal = |or: Ramp| mat(g, carried, "metal", or);
    let wood = || mat(g, carried, "wood", OAKWOOD);
    let bamboo = || mat(g, carried, "bamboo", BAMBOO);
    let clay = || mat(g, carried, "clay", REDCLAY);
    let stone = || mat(g, carried, "stone", GREYSTONE);
    let textile = |or: Ramp| mat(g, carried, "textiles", or);
    let grain = || mat(g, carried, "grain", GRAINS);
    let none = OAKWOOD;
    let (rows, a, b): (&Rows, Ramp, Ramp) = match g.id {
        "silkworm_cacoons" => (&COCOONS, none, none),
        "silk_thread" => (&BALL, r(PAPER0, SILK, PAPER1), none),
        "thread" => (&BALL, textile(CLOTH), none),
        "fabric" => (&BOLT, textile(CLOTH), none),
        "dyed_fabric" => (&BOLT, find(carried, "dye").unwrap_or(r(INDIGO, SKYBLUE, EGGBLUE)), none),
        "royal_blue_dyed_fabric" => (&BOLT, r(INDIGO, ROYAL, SKYBLUE), none),
        "cotton_bolls" => (&BOLLS, none, none),
        "bast_fiber" => (&HANK, textile(r(THATCH0, THATCH1, PAPER0)), none),
        "cotton_slivers" => (&SLIVER, CLOTH, none),
        "cotton_seeds" => (&SEEDS, r(WOOD0, TEABROWN, WALL1), none),
        "rope" => (&ROPE, textile(r(THATCH0, THATCH1, PAPER0)), none),
        "whole_grain" => (&SACK, STRAW, grain()),
        "hulled_grain" => (&GRAIN_HEAP, grain(), none),
        "flour" | "flour_powered" => (&FLOUR, none, none),
        "malt" => (&MALT, r(THATCH0, THATCH1, YCLAY), none),
        "safflower_blossoms" => (&FLOWER, none, none),
        "safflower_cakes" => (&CAKES, r(RED0, CRIMSON, RED2), none),
        "scholartree_buds" => (&BUDS, r(BULL1, BULL2, CANARY), none),
        "scholartree_bud_cakes" => (&CAKES, r(BRONZE0, GOLDYEL, CANARY), none),
        "green_vitriol_found" => (&CRYSTAL_ROCK, r(DKGREEN, BRGREEN, LTGREEN), none),
        "green_vitriol" => (&CRYSTALS, r(DKGREEN, BRGREEN, LTGREEN), none),
        "alum_found" => (&CRYSTAL_ROCK, r(WALL0, WALL2, EYE), none),
        "lye" => (&JAR, r(SMOKE0, SMOKE1, SMOKE2), none),
        "seeth_water" => (&BUCKET, r(INDIGO, SKYBLUE, EGGBLUE), none),
        "plums" => (&PLUMS, r(BLACKDYE, PURPLE, PCLAY), none),
        "gallnuts" => (&NUTS, r(WOOD0, TEABROWN, WOOD3), none),
        "lotus_blossoms" => (&LOTUS, none, none),
        "ash_glaze" => (&JAR, r(JADE0, JADE1, JADE2), none),
        "palace_glaze" => (&JAR, r(ROOFY0, ROOFY1, ROOFY2), none),
        "sugar" => (&SUGAR_CONE, find(carried, "sugar cane").unwrap_or(WHITE), none),
        "shaped_candy" => (&CANDY, none, none),
        "sea_salt" => (&HEAP, WHITE, none),
        "well_salt" => (&SALT_BLOCK, none, none),
        "clay_tiles" => (&TILES, clay(), none),
        "bricks" => (&BRICKS, clay(), none),
        "clay_palace_tiles" => (&TILES, r(ROOFY0, ROOFY1, ROOFY2), none),
        "clay_palace_bricks" => (&BRICKS, r(BRONZE0, GOLDYEL, ROOFY2), none),
        "porcelain_clay_paste" => (&CLAY, r(WALL1, WCLAY, SUGAR), none),
        "decorated_ceramic" => (&VASE, none, none),
        "ceramic_cup" => (&CUP, clay(), none),
        "temple_bell" => (&BELL, metal(BRONZE), none),
        "metal_pot" => (&POT, metal(IRON), none),
        "ceramic_pot_mold" | "ceramic_sycee_mold" | "sand_mold" => {
            let a = if g.id == "sand_mold" { SANDY } else { clay() };
            (&MOLD, a, none)
        }
        "candy_mold" | "palace_tile_mold" | "palace_brick_mold" => (&MOLD, wood(), none),
        "great_metal_statue" => (&STATUE, metal(BRONZE), none),
        "large_mirror" => (&MIRROR, metal(BRONZE), SILVER),
        "sycee" => (&SYCEE, metal(SILVER), none),
        "stone_anvil" => (&ANVIL, stone(), none),
        "metal_anvil" => (&ANVIL, metal(IRON), none),
        "mirror_pattern" => (&PATTERN, wood(), none),
        "die_pattern" => (&DIE_PATTERN, wood(), none),
        "knife" => (&KNIFE, metal(IRON), wood()),
        "metal_axe" => (&AXE, metal(IRON), wood()),
        "metal_hammer" => (&HAMMER, metal(IRON), wood()),
        "stone_hammer" => (&HAMMER, stone(), wood()),
        "flail" => (&FLAIL, wood(), wood()),
        "file" => (&FILE, metal(IRON), OAKWOOD),
        "needle" => (&NEEDLE, metal(STEELR), none),
        "wire" => (&WIRE, metal(COPPERR), none),
        "saw" => (&SAW, metal(IRON), wood()),
        "nail" => (&NAIL, metal(IRON), none),
        "die" => (&DIE, metal(IRON), none),
        "metal_chisel" => (&CHISEL, metal(IRON), wood()),
        "pick" => (&PICK, metal(IRON), wood()),
        "shovel" => (&SHOVEL, metal(IRON), wood()),
        "primitive_tongs" | "double_tongs" => (&TONGS, wood(), none),
        "forceps" => (&FORCEPS, metal(IRON), none),
        "basket" => (&BASKET, mat(g, carried, "wood", r(THATCH0, THATCH1, PAPER0)), none),
        "sickle" => (&SICKLE, metal(IRON), wood()),
        "scythe" => (&SCYTHE, metal(IRON), wood()),
        "billhook" => (&BILLHOOK, metal(IRON), wood()),
        "strong_pan" => (&PAN, metal(IRON), none),
        "cotton_gin" => (&GIN, wood(), none),
        "cotton_bow" | "tile_bow" => (&BOW, none, bamboo()),
        "spinning_wheel" => (&SPIN_WHEEL, wood(), none),
        "spool" => (&SPOOL, wood(), none),
        "waist_loom" => (&LOOM, wood(), r(INDIGO, SKYBLUE, EGGBLUE)),
        "wooden_tub" => (&TUB, wood(), none),
        "workbench_kit" | "kiln_kit" | "spinnery_kit" | "dye_house_kit" | "indigo_house_kit"
        | "loom_house_kit" | "wagon_kit" | "bin_kit" => return kit(g.id, wood()),
        "planks" => (&PLANKS, wood(), none),
        "pumpkin" => (&PUMPKIN, own(g, r(COPPER0, NEWT1, NEWT2)), none),
        "wagon_wheel" => (&WHEEL, wood(), none),
        "charcoal" => (&CHARCOAL, none, none),
        "mortar" => (&MORTAR, none, none),
        "beeswax" => (&WAX, none, none),
        "oil" => (&JAR, find(carried, "oil").unwrap_or(AMBER), none),
        "solder" => (&SOLDER, r(STONE1, TIN, WALL2), none),
        "copper_ore" => (&ORE_S, r(ORE_D, ORE, COPPER0), r(DKGREEN, BRGREEN, COPPER1)),
        "tin_sand" => (&HEAP, r(IRON0, ORE, STONE1), none),
        "iron_ore" => (&ORE_S, r(BRICK0, RCLAY, BRICK2), r(IRON0, IRON1, STEEL)),
        "silver_ore" => (&ORE_S, r(STONE0, STONE1, STONE2), r(STEEL, SILVER0, SILVER1)),
        "pyrite" => (&ORE_S, r(BRONZE0, BRONZE1, ROOFY2), r(BRONZE0, ROOFY2, CANARY)),
        "pyrolusite" => (&ORE_S, r(INK, COAL, IRON0), r(IRON0, IRON1, STEEL)),
        "ochre" => (&CLAY, r(COPPER0, GOLDYEL, ROOFY2), none),
        "oyster_lime" => (&OYSTER, none, none),
        "quicklime" => (&HEAP, WHITE, none),
        "coal" => (&COAL_, none, none),
        "coke" => (&COKE, none, none),
        "pine_resin" => (&RESIN, none, none),
        "rosin" => (&ROSIN, none, none),
        "pitch" => (&PITCH, none, none),
        "roller" => (&ROLLER, wood(), none),
        "sack" => (&EMPTY_SACK, none, none),
        "barrel" => (&BARREL, wood(), none),
        "tile_cylinder" => (&CYLINDER, wood(), none),
        "brick_frames" => (&FRAMES, wood(), none),
        "club" => (&CLUB, wood(), none),
        "earthenware_funnel" => (&FUNNEL, clay(), none),
        "huller" => (&HULLER, wood(), none),
        "winnower" => (&WINNOWER, wood(), none),
        "millstones" => (&MILLSTONES, stone(), none),
        "roll_crusher" => (&ROLL_CRUSHER, stone(), wood()),
        "potters_wheel" => (&POTTER_WHEEL, stone(), wood()),
        "strainer" => (&STRAINER, mat(g, carried, "bamboo", STRAW), none),
        "brush" => (&BRUSH, bamboo(), none),
        "brazier" => (&BRAZIER, metal(IRON), none),
        "paper" => (&PAPER, none, none),
        "statue_schematics" => (&SCHEMATIC, none, none),
        "rushes" => (&RUSHES, r(BULL0, BULL1, BULL2), none),
        "soybeans" => (&BEANS, r(THATCH1, YCLAY, PAPER1), none),
        "sand" => (&HEAP, SANDY, none),
        "palm_leaves" => (&FAN, r(LEAF0, LEAF1, LEAF2), none),
        "mulberry_leaves" => (&LEAVES, r(LEAF0, LEAF1, LEAF2), none),
        "limestone" | "granite" | "sandstone" | "marble" | "basalt" => (&STONE, stone(), none),
        "slate" => (&SLATE, stone(), none),
        "copper_ingot" | "tin_ingot" | "silver_ingot" | "wrought_iron_ingot" | "steel_ingot"
        | "bronze_ingot" => (&INGOT, metal(IRON), none),
        "pig_iron_ingot" => (&PIG_IRON, metal(IRON), none),
        _ => by_tags(g, carried),
    };
    paint(rows, a, b)
}

const STEELR: Ramp = r(IRON1, STEEL, SILVER1);
const COPPERR: Ramp = r(COPPER0, COPPER1, NEWT2);
const ORE_D: u8 = KCLAY;

/// Goods matched by what they are rather than by name.
fn by_tags(g: &GoodDef, carried: &[u16]) -> (&'static Rows, Ramp, Ramp) {
    let has = |t: &str| g.has_tag(tag(t));
    let o = own(g, OAKWOOD);
    if has("log") {
        (&LOG, o, o)
    } else if has("sticks") {
        (&STICKS, o, o)
    } else if has("bamboo") {
        (&BAMBOO_S, o, o)
    } else if has("clay") {
        (&CLAY, o, o)
    } else if has("dye") {
        (&JAR, o, o)
    } else if has("leaves") {
        (&SPRIG, o, o)
    } else if has("stalks") && has("grainy") {
        (&SHEAF, o, STRAW)
    } else if has("stalks") && has("sugar cane") || has("sugar cane") {
        let c = if has("brown sugar") { r(BLACKDYE, PURPLE, PCLAY) } else { r(BULL0, BULL2, PAPER0) };
        (&CANE, c, c)
    } else if has("stalks") {
        (&STALKS, o, o)
    } else if has("seeds") || has("nuts") {
        (&SEEDS, o, o)
    } else if has("ore") {
        (&ORE_S, GREYSTONE, find(carried, "metal").unwrap_or(IRON))
    } else {
        (&STONE, GREYSTONE, GREYSTONE)
    }
}

/// A kit: a timber crate bound in straw rope, with a painted mark for what it builds.
fn kit(id: &str, wood: Ramp) -> Sprite {
    let mut s = grid(&KIT, &[('a', wood.d), ('b', wood.m), ('c', wood.l), ('H', THATCH1)]);
    // the mark on the crate's face, in the gap at (3..5, 3..6)
    let mark: [&str; 3] = match id {
        "workbench_kit" => ["ii", ".n", ".n"],
        "kiln_kit" => ["RO", "Rl", "QQ"],
        "spinnery_kit" => ["WG", "Gk", "WG"],
        "dye_house_kit" => ["vv", "pv", "pp"],
        "indigo_house_kit" => ["fq", "pf", "pp"],
        "loom_house_kit" => ["Wr", "rW", "Wr"],
        "wagon_kit" => ["nU", "Un", "nU"],
        _ => ["UU", "nn", "UU"],
    };
    let m = grid(&mark, KEY);
    s.blit(&m, 3, 3);
    s.outlined()
}

// ---- great works ------------------------------------------------------------------------------

/// The plinth under a great work: a stepped white marble base.
fn plinth(s: &mut Sprite) {
    let (w, h) = (s.w, s.h);
    s.rect(1, h - 4, w - 2, 2, WALL2);
    s.rect(1, h - 3, w - 2, 1, WALL1);
    s.rect(0, h - 2, w, 2, WALL1);
    s.rect(0, h - 1, w, 1, WALL0);
    for x in (2..w - 1).step_by(4) {
        s.set(x, h - 2, WALL0);
    }
}

/// The delivered great work standing on its plinth, about 20 x 24.
pub fn great_work(gi: u16) -> Sprite {
    let id = GOODS.get(gi as usize).map_or("", |g| g.id);
    let mut s = Sprite::new(18, 22);
    match id {
        "temple_bell" => {
            // a bronze bell hanging in a red frame
            s.rect(1, 1, 16, 2, RED1);
            s.rect(0, 0, 18, 1, RED2);
            s.rect(2, 3, 1, 15, RED1);
            s.rect(15, 3, 1, 15, RED1);
            s.rect(8, 3, 2, 2, BRONZE0);
            s.ellipse(9, 9, 4, 4, BRONZE1);
            s.rect(4, 9, 11, 7, BRONZE1);
            s.rect(4, 15, 11, 1, BRONZE0);
            s.rect(4, 10, 2, 5, ROOFY2);
            s.rect(12, 9, 3, 6, BRONZE0);
            s.rect(5, 12, 9, 1, BRONZE0);
            for x in [7, 10] {
                s.set(x, 8, BRONZE0);
                s.set(x, 10, BRONZE0);
            }
            s.rect(8, 16, 2, 1, BRONZE0);
        }
        "great_metal_statue" => {
            // a seated sage in bronze
            s.ellipse(9, 4, 3, 3, BRONZE1);
            s.rect(8, 0, 2, 2, BRONZE0);
            s.ellipse(9, 13, 6, 6, BRONZE1);
            s.rect(3, 13, 13, 5, BRONZE1);
            shade_mass(&mut s, 9, 11, 7, 8, BRONZE1, BRONZE0, ROOFY2);
            s.rect(6, 12, 6, 2, BRONZE0);
            s.rect(7, 12, 4, 1, ROOFY2);
            s.set(8, 4, INK);
            s.set(10, 4, INK);
            s.rect(8, 6, 3, 1, BRONZE0);
            s.rect(2, 17, 14, 1, BRONZE0);
        }
        "large_mirror" => {
            // a great round bronze mirror on a carved stand, its face silver
            s.ellipse(9, 8, 8, 8, BRONZE0);
            s.ellipse(9, 8, 7, 7, BRONZE1);
            s.ellipse(9, 8, 5, 5, SILVER0);
            s.ellipse(8, 7, 3, 3, SILVER1);
            s.rect(6, 4, 2, 1, EYE);
            s.set(5, 5, EYE);
            for (x, y) in [(9, 0), (17, 8), (1, 8), (3, 2), (15, 2)] {
                s.set(x, y, ROOFY2);
            }
            s.rect(8, 16, 3, 2, WOOD1);
            s.rect(5, 17, 9, 1, WOOD2);
        }
        "royal_blue_dyed_fabric" => {
            // a royal blue robe on a stand, gold trim and a dragon roundel
            s.rect(1, 2, 16, 1, WOOD1);
            s.rect(8, 0, 2, 18, WOOD1);
            s.rect(3, 3, 12, 15, ROYAL);
            s.rect(1, 3, 3, 7, ROYAL);
            s.rect(14, 3, 3, 7, ROYAL);
            s.rect(1, 9, 3, 1, GOLDYEL);
            s.rect(14, 9, 3, 1, GOLDYEL);
            s.line(6, 3, 9, 7, GOLDYEL);
            s.line(12, 3, 9, 7, GOLDYEL);
            s.rect(3, 17, 12, 1, GOLDYEL);
            s.rect(3, 3, 1, 15, INDIGO);
            s.ellipse(9, 12, 2, 2, GOLDYEL);
            s.set(9, 12, ROYAL);
            s.rect(4, 14, 1, 3, SKYBLUE);
            s.rect(8, 16, 2, 2, WOOD2);
        }
        "sycee" => {
            // a heap of silver boat ingots
            let boat = grid(
                &["c.cc.c", "bcbbcb", ".bbba."],
                &[('a', STEEL), ('b', SILVER0), ('c', SILVER1)],
            )
            .outlined();
            for (x, y) in [(0, 14), (6, 14), (12, 14), (3, 10), (9, 10), (6, 6)] {
                s.blit(&boat, x, y);
            }
        }
        "clay_palace_tiles" => {
            // a stack of imperial yellow glazed roof tiles
            for (i, y) in (4..18).step_by(3).enumerate() {
                let x0 = 2 + (i % 2) as i32;
                for x in (x0..x0 + 13).step_by(3) {
                    s.rect(x, y, 3, 3, ROOFY1);
                    s.rect(x, y, 3, 1, ROOFY2);
                    s.set(x + 2, y + 2, ROOFY0);
                }
            }
            s.rect(2, 18, 14, 1, ROOFY0);
        }
        _ => {
            // a decorated porcelain vase, white with blue
            s.ellipse(9, 12, 7, 6, WALL2);
            s.rect(6, 1, 7, 6, WALL2);
            s.rect(5, 0, 9, 2, WALL2);
            s.rect(6, 17, 7, 2, WALL2);
            shade_mass(&mut s, 9, 12, 7, 6, WALL2, WALL1, EYE);
            s.rect(5, 1, 9, 1, PORC);
            s.rect(3, 9, 13, 1, PORC);
            s.rect(6, 17, 7, 1, PORC);
            for (x, y) in [(6, 12), (9, 11), (12, 13), (8, 14), (11, 15), (5, 14), (13, 10)] {
                s.set(x, y, PORC);
                s.set(x + 1, y, SKYBLUE);
            }
            s.line(7, 3, 11, 5, PORC);
        }
    }
    let work = trim_top(&s.outlined());
    // drop the work onto the plinth: its lowest row rests on the plinth's top
    let mut bottom = work.h - 1;
    while bottom > 0 && (0..work.w).all(|x| work.get(x, bottom) == 0) {
        bottom -= 1;
    }
    let mut base = Sprite::new(20, 5);
    plinth(&mut base);
    let base = base.outlined();
    let h = (bottom + 1 + base.h - 2).min(28);
    let mut full = Sprite::new(22, h);
    full.blit(&base, 0, h - base.h);
    full.blit(&work, 0, h - base.h + 2 - (bottom + 1));
    trim_top(&full)
}
