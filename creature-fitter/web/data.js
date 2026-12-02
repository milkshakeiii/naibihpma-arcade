// Creature Fitter game data, from design/data.md (Henry's decisions) and design/points-draft.md
// (Claude's draft point costs, under review). Sizes are S, M, L, or '-' for one-size items.
const CF_DATA = (() => {
  'use strict';
  const SIZES = ['S', 'M', 'L'];
  // Build an item's sizes from per-size arrays (null where a size doesn't exist).
  function sized(sizes, fn) {
    const out = {};
    sizes.forEach((s, i) => { if (s) out[s] = fn(i); });
    return out;
  }
  const items = [];
  function item(id, name, slot, sizes, kind, extra) {
    items.push(Object.assign({ id, name, slot, kind, sizes }, extra || {}));
  }
  const SML = SIZES;
  const ONE = ['-'];

  // ---- internal stat items ----
  item('heart', 'Heart', 'internal', sized(SML, (i) => ({ points: [6, 14, 26][i], body: [25, 50, 85][i], mind: 0,
    stats: { maxHp: [45, 125, 225][i], hpRegen: [0, 1, 2][i] } })), 'stat');
  item('spirit', 'Spirit', 'internal', sized(SML, (i) => ({ points: [6, 14, 26][i], body: 0, mind: [25, 50, 85][i],
    stats: { maxMana: [30, 80, 150][i], manaRegen: [1, 2, 4][i] } })), 'stat');
  item('learning', 'Learning', 'internal', sized(ONE, () => ({ points: 6, body: 10, mind: 0, stats: { mind: 30 } })), 'stat');
  item('training', 'Training', 'internal', sized(ONE, () => ({ points: 6, body: 0, mind: 10, stats: { body: 30 } })), 'stat');
  item('eyes', 'Eyes', 'internal', sized(SML, (i) => ({ points: [5, 10, 17][i], body: 0, mind: [10, 20, 35][i],
    stats: { accPct: [15, 25, 40][i] } })), 'stat');
  item('muscle', 'Muscle', 'internal', sized(SML, (i) => ({ points: [5, 10, 17][i], body: [10, 20, 35][i], mind: 0,
    stats: { weaponPct: [10, 18, 30][i] } })), 'stat');
  item('focus', 'Focus', 'internal', sized(SML, (i) => ({ points: [5, 10, 17][i], body: 0, mind: [10, 20, 35][i],
    stats: { spellPct: [10, 18, 30][i] } })), 'stat');
  item('reflexes', 'Reflexes', 'internal', sized(SML, (i) => ({ points: [6, 12, 20][i], body: [10, 25, 45][i], mind: 0,
    stats: { dodge: [30, 60, 100][i] } })), 'stat');
  item('bravery', 'Bravery', 'internal', sized(SML, (i) => ({ points: [5, 10, 16][i], body: 0, mind: [10, 25, 45][i],
    stats: { dr: { slashing: [3, 5, 8][i], bludgeoning: [3, 5, 8][i] } } })), 'stat');
  item('fervor', 'Fervor', 'internal', sized(['S', null, 'L'], (i) => ({ points: [6, 0, 18][i], body: 0, mind: [15, 0, 45][i],
    stats: { fervorPct: [10, 0, 25][i] } })), 'stat');
  // fancy internals
  item('hunters_eyes', "Hunter's Eyes", 'internal', sized(SML, (i) => ({ points: [10, 20, 34][i], body: 0, mind: [10, 20, 35][i],
    stats: { accPct: [15, 25, 40][i], weaponPct: [5, 9, 15][i] } })), 'stat', { fancy: true });
  item('berserker_muscle', 'Berserker Muscle', 'internal', sized(SML, (i) => ({ points: [10, 20, 34][i], body: [10, 20, 35][i], mind: 0,
    stats: { weaponPct: [10, 18, 30][i], atkSpeedPct: [5, 9, 15][i] } })), 'stat', { fancy: true });
  item('arcane_focus', 'Arcane Focus', 'internal', sized(SML, (i) => ({ points: [10, 20, 34][i], body: 0, mind: [10, 20, 35][i],
    stats: { spellPct: [10, 18, 30][i], manaRegen: [1, 1, 2][i] } })), 'stat', { fancy: true });
  item('quicksilver', 'Quicksilver Reflexes', 'internal', sized(SML, (i) => ({ points: [12, 24, 40][i], body: [10, 25, 45][i], mind: 0,
    stats: { dodge: [30, 60, 100][i], speed: [0.05, 0.1, 0.15][i] } })), 'stat', { fancy: true });
  item('great_heart', 'Great Heart', 'internal', sized(SML, (i) => ({ points: [12, 28, 52][i], body: [25, 50, 85][i], mind: 0,
    stats: { maxHp: [45, 125, 225][i], hpRegen: [0, 1, 2][i], maxMana: [15, 40, 75][i] } })), 'stat', { fancy: true });
  item('deep_spirit', 'Deep Spirit', 'internal', sized(SML, (i) => ({ points: [12, 28, 52][i], body: 0, mind: [25, 50, 85][i],
    stats: { maxMana: [30, 80, 150][i], manaRegen: [1, 2, 4][i], maxHp: [20, 60, 110][i] } })), 'stat', { fancy: true });
  item('discipline', 'Discipline', 'internal', sized(ONE, () => ({ points: 12, body: 10, mind: 0, stats: { mind: 30, body: 15 } })), 'stat', { fancy: true });

  // ---- worn ----
  item('armor', 'Armor', 'worn', sized(SML, (i) => ({ points: [6, 13, 24][i], body: [15, 35, 70][i], mind: 0,
    stats: { dr: { slashing: [3, 6, 10][i], piercing: [3, 6, 10][i], bludgeoning: [3, 6, 10][i] }, dodgeMult: [1, 1, 0.75][i] } })), 'stat');
  [['frost_ward', 'Frost Ward', 'cold'], ['fire_ward', 'Fire Ward', 'fire'], ['shock_ward', 'Shock Ward', 'lightning'],
    ['acid_ward', 'Acid Ward', 'acid'], ['poison_ward', 'Poison Ward', 'poison']].forEach(([id, name, el]) =>
    item(id, name, 'worn', sized(SML, (i) => ({ points: [4, 8, 14][i], body: 0, mind: [10, 25, 45][i],
      stats: { dr: { [el]: [4, 8, 14][i] } } })), 'stat'));
  item('thick_skin', 'Thick Skin', 'worn', sized(['M'], () => ({ points: 12, body: 30, mind: 0,
    stats: { dr: { piercing: 6, bludgeoning: 6 } } })), 'stat');
  item('cloak', 'Cloak', 'worn', sized(SML, (i) => ({ points: [6, 12, 20][i], body: 0, mind: [10, 20, 35][i],
    stats: { dodge: [20, 40, 70][i] } })), 'stat');
  item('shadow_cloak', 'Shadow Cloak', 'worn', sized(SML, (i) => ({ points: [12, 24, 40][i], body: 0, mind: [10, 20, 35][i],
    stats: { dodge: [20, 40, 70][i], speed: [0.05, 0.1, 0.15][i] } })), 'stat', { fancy: true });
  item('grips', 'Grips', 'worn', sized(SML, (i) => ({ points: [6, 12, 20][i], body: [10, 20, 35][i], mind: 0,
    stats: { atkSpeedPct: [10, 18, 30][i] } })), 'stat');
  item('feet', 'Feet', 'worn', sized(SML, (i) => ({ points: [4, 8, 13][i], body: [10, 20, 35][i], mind: 0,
    stats: { speed: [0.1, 0.2, 0.3][i] } })), 'stat');
  item('poison_glands', 'Poison Glands', 'worn', sized(SML, (i) => ({ points: [5, 10, 17][i], body: [10, 20, 35][i], mind: 0,
    stats: { poisonOnHit: [3, 6, 10][i] } })), 'stat');
  item('water_amulet', 'Water Amulet', 'worn', sized(SML, (i) => ({ points: [8, 16, 28][i], body: 0, mind: [15, 30, 55][i],
    aura: { kind: 'regen', radius: [3, 4, 5][i], pct: [0.5, 1, 1.5][i] } })), 'aura');
  item('fire_amulet', 'Fire Amulet', 'worn', sized(['M'], () => ({ points: 20, body: 25, mind: 60,
    aura: { kind: 'meleeHeat', radius: 3, heat: 1 } })), 'aura');

  // ---- held: weapons ----
  function weapon(id, name, sizes, f, extra) {
    item(id, name, (extra && extra.slot) || 'held', sized(sizes, f), 'weapon', Object.assign({ weapon: true }, extra || {}));
  }
  weapon('short_sword', 'Short Sword', ONE, () => ({ points: 8, body: 15, mind: 5,
    action: { kind: 'attack', dmg: 10, type: 'piercing', every: 1, acc: 100, reach: 1 } }));
  weapon('longsword', 'Longsword', ONE, () => ({ points: 14, body: 40, mind: 10,
    action: { kind: 'attack', dmg: 18, type: 'slashing', every: 1.5, acc: 75, reach: 1 } }));
  weapon('greatsword', 'Greatsword', ONE, () => ({ points: 22, body: 80, mind: 15,
    action: { kind: 'attack', dmg: 40, type: 'slashing', every: 2.5, acc: 50, reach: 1 } }));
  weapon('spear', 'Spear', SML, (i) => ({ points: [8, 14, 24][i], body: [12, 35, 70][i], mind: [5, 10, 15][i],
    action: { kind: 'attack', dmg: [9, 16, 30][i], type: 'piercing', every: [1, 1.4, 2.2][i], acc: [105, 85, 60][i], reach: [1, 1, 2][i] } }));
  weapon('slingshot', 'Slingshot', ['S', 'M'], (i) => ({ points: [6, 12][i], body: [10, 25][i], mind: [5, 10][i],
    action: { kind: 'attack', dmg: [6, 12][i], type: 'bludgeoning', every: [1.2, 1.8][i], acc: [90, 75][i], range: [5, 7][i] } }));
  weapon('bow', 'Bow and Arrow', SML, (i) => ({ points: [12, 22, 36][i], body: [25, 55, 100][i], mind: [15, 25, 35][i],
    action: { kind: 'attack', dmg: [9, 16, 30][i], type: 'piercing', every: [1.2, 1.6, 2.2][i], acc: [100, 85, 70][i], range: [7, 9, 11][i] } }),
    { slot: 'held+worn' });
  weapon('rapier', 'Rapier', ONE, () => ({ points: 16, body: 15, mind: 5,
    action: { kind: 'attack', dmg: 12, type: 'piercing', every: 0.9, acc: 120, reach: 1 } }), { fancy: true });
  weapon('glaive', 'Glaive', ONE, () => ({ points: 44, body: 80, mind: 15,
    action: { kind: 'attack', dmg: 40, type: 'slashing', every: 2.5, acc: 60, reach: 2 } }), { fancy: true });
  item('shield', 'Shield', 'held', sized(SML, (i) => ({ points: [7, 14, 24][i], body: [15, 35, 65][i], mind: 0,
    stats: { dr: { slashing: [4, 7, 12][i], piercing: [4, 7, 12][i] } } })), 'stat');

  // ---- held: spells ----
  function spell(id, name, sizes, f, extra) {
    item(id, name, 'held', sized(sizes, f), 'spell', Object.assign({ spell: true }, extra || {}));
  }
  [['frost_bolt', 'Frost Bolt', 'cold'], ['fire_bolt', 'Fire Bolt', 'fire'], ['shock_bolt', 'Shock Bolt', 'lightning']].forEach(([id, name, el]) =>
    spell(id, name, SML, (i) => ({ points: [8, 16, 30][i], body: [0, 5, 10][i], mind: [20, 45, 80][i],
      action: { kind: 'bolt', dmg: [25, 55, 120][i], type: el, mana: [6, 12, 24][i], cd: [2, 3, 4][i], acc: [120, 100, 80][i], range: [6, 7, 8][i] } })));
  [['acid_splash', 'Acid Splash', 'acid'], ['fireball', 'Fireball', 'fire']].forEach(([id, name, el]) =>
    spell(id, name, ['M', 'L'], (i) => ({ points: [20, 36][i], body: [5, 10][i], mind: [55, 95][i],
      action: { kind: 'area', dmg: [35, 75][i], type: el, mana: [18, 36][i], area: [3, 5][i], cd: [4, 6][i], acc: [90, 70][i], range: [6, 7][i] } })));
  spell('hold', 'Hold', ['M', 'L'], (i) => ({ points: [24, 40][i], body: 0, mind: [60, 100][i],
    action: { kind: 'hold', mana: [24, 42][i], dur: [3, 5][i], cd: [10, 12][i], acc: [90, 80][i], range: [6, 7][i] } }), { fancy: true });
  spell('mana_flood', 'Mana Flood', ['M', 'L'], (i) => ({ points: [18, 32][i], body: 0, mind: [50, 90][i],
    action: { kind: 'flood', mana: [18, 36][i], amount: [60, 150][i], cd: [6, 8][i], acc: [100, 90][i], range: [6, 7][i] } }), { fancy: true });
  spell('chain_lightning', 'Chain Lightning', ['L'], () => ({ points: 40, body: 10, mind: 95,
    action: { kind: 'chain', dmg: 80, type: 'lightning', mana: 36, cd: 6, acc: 90, range: 7, jumps: 2, jumpDmg: 40, jumpRange: 3 } }), { fancy: true });
  spell('energy_ballista', 'Energy Ballista', ['L'], () => ({ points: 34, body: 20, mind: 90,
    action: { kind: 'bolt', dmg: 60, type: 'piercing', mana: 30, cd: 5, acc: 110, range: 18 } }));

  // ---- held: heat ----
  item('staff', "Summoner's Staff", 'held', sized(SML, (i) => ({ points: [8, 16, 28][i], body: 0, mind: [15, 35, 65][i],
    action: { kind: 'heat', mana: [6, 12, 24][i], heat: [15, 35, 80][i], cd: [2, 3, 4][i] } })), 'heat');
  item('stance', 'Summoning Stance', 'held2', sized(SML, (i) => ({ points: [8, 16, 28][i], body: 0, mind: [15, 35, 60][i],
    action: { kind: 'stance', hpLoss: [0.5, 1, 2][i], heat: [4, 9, 20][i] } })), 'heat');

  const species = {
    newt: { name: 'Newt', size: 1, slots: { held: 2, worn: 2, internal: 2 }, mind: 75, body: 75, speed: 1.5, points: 20,
      passive: 'Dodge from its internal items is 25% stronger.' },
    toad: { name: 'Toad', size: 2, slots: { held: 2, worn: 3, internal: 3 }, mind: 50, body: 150, speed: 1.0, points: 30,
      passive: 'Gains mana equal to 10% of HP lost; +20% HP regen from effects that raise it.' },
    axolotl: { name: 'Axolotl', size: 1, slots: { held: 4, worn: 1, internal: 2 }, mind: 110, body: 40, speed: 1.0, points: 35,
      passive: 'Regeneration: heals HP equal to 25% of the mana it spends.' },
    salamander: { name: 'Salamander', size: 2, slots: { held: 4, worn: 4, internal: 4 }, mind: 150, body: 150, speed: 1.2, points: 50,
      passive: '+30% fire damage; takes 5 less fire damage.' },
    frog: { name: 'Frog', size: 1, slots: { held: 4, worn: 2, internal: 3 }, mind: 80, body: 160, speed: 1.6, points: 55,
      passive: 'Leap: moves over other creatures and never provokes attacks of opportunity.' },
    olm: { name: 'Olm', size: 1, slots: { held: 1, worn: 4, internal: 6 }, mind: 200, body: 60, speed: 0.8, points: 60,
      passive: 'Can wear held spell items in its worn slots.' },
    caecilian: { name: 'Giant Caecilian', size: 3, slots: { held: 0, worn: 8, internal: 8 }, mind: 200, body: 200, speed: 0.6, points: 80,
      passive: 'Can wear weapons in its worn slots; +30% max HP and mana from internal items.' },
  };
  const byId = {};
  for (const it of items) byId[it.id] = it;
  // Point costs: simulation price draft 2 (Claude, from self-play, for Henry's review; see
  // design/points-draft-2.md). The points in the item definitions above are draft 1.
  const PRICES = {"species":{"newt":20,"toad":30,"axolotl":35,"salamander":50,"frog":55,"olm":60,"caecilian":80},"items":{"heart":{"S":14,"M":61,"L":82},"spirit":{"S":3,"M":51,"L":51},"learning":{"-":6},"training":{"-":6},"eyes":{"S":1,"M":2,"L":3},"muscle":{"S":3,"M":4,"L":5},"focus":{"S":1,"M":1,"L":1},"reflexes":{"S":3,"M":5,"L":8},"bravery":{"S":5,"M":5,"L":8},"fervor":{"S":1,"L":1},"hunters_eyes":{"S":3,"M":4,"L":5},"berserker_muscle":{"S":5,"M":8,"L":8},"arcane_focus":{"S":14,"M":14,"L":14},"quicksilver":{"S":5,"M":5,"L":9},"great_heart":{"S":11,"M":73,"L":73},"deep_spirit":{"S":9,"M":65,"L":77},"discipline":{"-":12},"armor":{"S":14,"M":20,"L":29},"frost_ward":{"S":2,"M":4,"L":5},"fire_ward":{"S":2,"M":4,"L":5},"shock_ward":{"S":5,"M":5,"L":5},"acid_ward":{"S":2,"M":4,"L":5},"poison_ward":{"S":2,"M":4,"L":5},"thick_skin":{"M":12},"cloak":{"S":2,"M":7,"L":7},"shadow_cloak":{"S":4,"M":5,"L":11},"grips":{"S":3,"M":4,"L":9},"feet":{"S":1,"M":1,"L":2},"poison_glands":{"S":5,"M":23,"L":23},"water_amulet":{"S":6,"M":10,"L":12},"fire_amulet":{"M":5},"short_sword":{"-":15},"longsword":{"-":20},"greatsword":{"-":20},"spear":{"S":18,"M":20,"L":20},"slingshot":{"S":21,"M":33},"bow":{"S":34,"M":45,"L":95},"rapier":{"-":24},"glaive":{"-":22},"shield":{"S":5,"M":7,"L":8},"frost_bolt":{"S":29,"M":48,"L":48},"fire_bolt":{"S":40,"M":42,"L":42},"shock_bolt":{"S":24,"M":54,"L":54},"acid_splash":{"M":7,"L":8},"fireball":{"M":7,"L":13},"hold":{"M":9,"L":9},"mana_flood":{"M":8,"L":8},"chain_lightning":{"L":18},"energy_ballista":{"L":12},"staff":{"S":6,"M":7,"L":9},"stance":{"S":10,"M":19,"L":43}}};
  for (const id in PRICES.items) for (const sz in PRICES.items[id]) byId[id].sizes[sz].points = PRICES.items[id][sz];
  for (const id in PRICES.species) species[id].points = PRICES.species[id];
  return {
    // Henry, after the rush problem (2026-12-01): "Faster heat, bigger discounts, and possibly accelerating
    // returns for filling up your thermometer." All heat from creatures and items x1.5, coming in up to
    // 1.5x faster again as the thermometer fills; a creature at heat 1000 costs 10% of its points.
    budget: 850, maxDiscount: 0.9, heatMult: 1.5, heatAccel: 0.5, stoneHp: 1500, heatMax: 1000,
    species, items, byId,
    damageTypes: ['slashing', 'piercing', 'bludgeoning', 'fire', 'cold', 'lightning', 'acid', 'poison'],
  };
})();
if (typeof module !== 'undefined') module.exports = CF_DATA;
