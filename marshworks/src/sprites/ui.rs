//! Interface icons: 7 x 7 character grids hulled in ink to 9 x 9.
use super::Icon;
use crate::art::*;

const KEY: &[(char, u8)] = &[
    ('t', TEXT), ('d', TEXT_DIM), ('B', BRONZE1), ('O', ROOFY2), ('b', BRONZE0), ('k', INK),
    ('W', WALL2), ('p', PORC), ('r', RED1), ('R', BAD), ('n', WOOD1), ('u', WOOD2), ('U', WOOD3),
    ('I', STEEL), ('i', IRON0), ('h', HEART), ('H', PINK), ('z', ZZZ), ('y', HILITE),
    ('Y', CANARY), ('o', GOLDYEL), ('v', SKYBLUE), ('V', EGGBLUE), ('c', WALL1), ('C', WALL2),
    ('G', GOOD), ('m', CYC2), ('M', CYC1), ('f', LEAF1), ('F', LEAF2), ('s', STONE1),
    ('S', STONE2), ('Q', BRICK1), ('q', BRICK2), ('a', WARN), ('N', THATCH1), ('E', PAPER1),
    ('e', SILVER1), ('j', HERON0), ('J', HERON1), ('K', HERON2), ('x', BEAK), ('P', PUPIL),
    ('w', EYE), ('g', JADE1),
];

pub fn icon(i: Icon) -> Sprite {
    use Icon::*;
    let rows: [&str; 7] = match i {
        Renown => ["..BBB..", ".BOOOB.", "BOkkkBb", "BOk.kBb", "BOkkkBb", ".BBBbb.", "..bbb.."],
        Food => ["...W...", ".WWWWW.", "WWWWWWW", "ppppppp", ".pWWWp.", "..pWp..", "..ppp.."],
        Bed => ["n......", "nWW....", "nWWrrrr", "nrrrrrr", "nnnnnnn", "n.....n", "n.....n"],
        Heart => [".......", ".hh.hh.", "hHhhhhh", "hhhhhhh", ".hhhhh.", "..hhh..", "...h..."],
        Zzz => ["zzzz...", "..z....", ".z.....", "zzzz...", "....zzz", ".....z.", "....zzz"],
        Hammer => [".IIIII.", ".IIIIi.", "...u...", "...u...", "...u...", "...u...", "...n..."],
        Question => [".yyyy..", "yy..yy.", "....yy.", "...yy..", "..yy...", ".......", "..yy..."],
        Pause => [".tt.tt.", ".tt.tt.", ".tt.tt.", ".tt.tt.", ".tt.tt.", ".tt.tt.", ".dd.dd."],
        Play => [".t.....", ".tt....", ".ttt...", ".tttt..", ".ttt...", ".tt....", ".d....."],
        Fast => [".......", "t...t..", "tt..tt.", "ttt.ttt", "tt..tt.", "t...t..", "......."],
        Bin => ["nnnnnnn", "nUnUnUn", "nUnUnUn", "nnnnnnn", "nUnUnUn", "nUnUnUn", "nnnnnnn"],
        Hire => [".m.m.m.", ".m.m.m.", ".mmmmm.", "Mmmmmm.", ".Mmmmm.", "..mmm..", "..MMM.."],
        Build => ["......n", ".....n.", "....i..", "..III..", ".IIIII.", "IIIII..", "III...."],
        Demolish => ["IIIII..", "I.n.I..", "..n....", "...n...", "....n..", ".Qq.Qq.", "QQQQQQQ"],
        Road => ["..sSs..", "..SSS..", ".sSsSs.", ".SSSSS.", "sSSsSSs", "SSSSSSS", "SsSSSsS"],
        Bridge => [".......", "..rrr..", ".r.r.r.", "uuuuuuu", "uu...uu", "u.....u", "vvvvvvv"],
        Dike => ["v.SSSSS", "vvsssss", "v.sSsSs", "vvsssss", "v.SsSsS", "vvsssss", "vvSSSSS"],
        Sell => ["...n...", "nnnnnnn", "n..n..n", "n..n..n", "OO.n.OO", "...n...", ".nnnnn."],
        Pin => ["..RRR..", ".RwRRR.", ".RRRRR.", "..RRR..", "...n...", "...n...", "...n..."],
        Star => ["...Y...", "...Y...", "YYYYYYY", ".YYYYY.", "..YYY..", ".YY.YY.", "Y.....Y"],
        Warning => ["...a...", "..aaa..", "..aka..", ".aakaa.", ".aaaaa.", "aaakaaa", "aaaaaaa"],
        Flood => ["..V..V.", ".vVv.vV", "v...v..", "..V..V.", ".vVv.vV", "v...v..", "vvvvvvv"],
        Heron => ["..jj...", ".jKPxxx", ".jK....", "..K....", ".jKj...", "jJJJj..", ".jjj..."],
        Tool => ["..II...", ".IIIn..", "..IIn..", "....n..", ".....n.", "......n", "......."],
        Clock => ["..WWW..", ".WWkWW.", "WWWkWWW", "WWWkkWW", "WWWWWWW", ".WWWWW.", "..WWW.."],
        Sun => ["...Y...", ".Y.Y.Y.", "..ooo..", "YYoooYY", "..ooo..", ".Y.Y.Y.", "...Y..."],
        Moon => ["..eee..", ".ee....", "ee.....", "ee.....", "ee.....", ".ee....", "..eee.."],
        Rain => [".ccc...", "cCCCcc.", "CCCCCCc", ".......", "v.v.v..", ".v.v.v.", "v.v.v.."],
        Snow => ["...w...", ".w.w.w.", "..www..", "wwwwwww", "..www..", ".w.w.w.", "...w..."],
        Leaf => ["....FFF", "...FfFF", "..FfFFF", ".FfFFF.", ".fFFF..", "f......", "......."],
        Stuck => ["uuuuuuu", "uRuuuRu", "uuRuRuu", "uuuRuuu", "uuRuRuu", "uRuuuRu", "uuuuuuu"],
        Arrow => [".......", "....t..", "....tt.", "ttttttt", "....tt.", "....t..", "......."],
        Cross => ["RR...RR", ".RR.RR.", "..RRR..", "...R...", "..RRR..", ".RR.RR.", "RR...RR"],
        Check => ["......G", ".....GG", "....GG.", "G..GG..", "GGGG...", ".GG....", "......."],
        Crown => ["o..o..o", "oo.o.oo", "ooooooo", "oRoooRo", "ooooooo", "OOOOOOO", "......."],
        Folk => ["..NNN..", ".NNNNN.", "..mmm..", ".vvvvv.", "m.vvv.m", "..v.v..", "..v.v.."],
        Upkeep => [".BBB...", "BOOOB..", "BOkOB..", "BOOOB..", ".BBB...", "....RRR", "......."],
        Speech => [".WWWWW.", "WWWWWWW", "WkWkWkW", "WWWWWWW", ".WWWWW.", ".WW....", ".W....."],
        Fist => [".......", ".mMmMm.", ".mMmMmm", ".mmmmMm", ".mmmmm.", "..mmm..", "..MMM.."],
        Eye => [".......", "..www..", ".wwvww.", "wwvPvww", ".wwvww.", "..www..", "......."],
        Scroll => ["nnnnnnn", ".EEEEE.", ".EkkkE.", ".EEEEE.", ".EkkEE.", ".EEEEE.", "nnnnnnn"],
        Auto => ["..ttt.t", ".t...tt", "t...ttt", "t.....t", "ttt...t", "tt...t.", "t.ttt.."],
    };
    grid(&rows, KEY).outlined()
}
