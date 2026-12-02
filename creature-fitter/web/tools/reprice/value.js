// What a creature brings to a battle, as a few numbers the repricer can weigh.
const D = require('../../data.js');
const E = require('../../engine.js');
const PHYS = ['slashing', 'piercing', 'bludgeoning'], ELEM = ['fire', 'cold', 'lightning', 'acid', 'poison'];
const accF = (acc) => acc / (acc + 30);
function creature(fit) {
  const st = E.computeStats(fit), area = D.species[fit.species].size ** 2;
  const regen = st.manaRegen + 0.01;
  let melee = 0, ranged = 0, spell = 0, splash = 0, control = 0, heat = 0, stance = 0, burst = 0;
  const pool = 0.25 * st.maxMana + 10 * st.manaRegen;  // mana to spend in the first ten seconds
  for (const a of st.actions) {
    const acc = (a.acc || 0) * (1 + st.accPct / 100);
    const sal = fit.species === 'salamander' && a.type === 'fire' ? 1.3 : 1;
    if (a.kind === 'attack') {
      const rate = (1 + st.atkSpeedPct / 100) / a.every;
      const d = (a.dmg * (1 + st.weaponPct / 100) * sal + (PHYS.includes(a.type) ? st.poisonOnHit : 0)) * rate * accF(acc);
      if (a.range) ranged += d; else melee += d * (a.reach > 1 ? 1.15 : 1);
    } else if (a.kind === 'bolt' || a.kind === 'chain') {
      const dmg = a.kind === 'chain' ? a.dmg + a.jumps * a.jumpDmg * 0.6 : a.dmg;
      spell += dmg * (1 + st.spellPct / 100) * sal / Math.max(a.cd, a.mana / regen) * accF(acc) * (a.range > 10 ? 1.15 : 1);
      burst += dmg * (1 + st.spellPct / 100) * sal * Math.min(10 / a.cd, pool / a.mana) * accF(acc);
    } else if (a.kind === 'area') splash += a.dmg * (1 + st.spellPct / 100) * sal * 2 / Math.max(a.cd, a.mana / regen) * accF(acc);
    else if (a.kind === 'hold' || a.kind === 'flood') control += 1 / Math.max(1, a.mana / regen / a.cd);
    else if (a.kind === 'heat') heat += a.heat / Math.max(a.cd, a.mana / regen);
    else if (a.kind === 'stance') stance += a.heat;
  }
  const hp = st.maxHp / 100;
  const drP = PHYS.reduce((s, t) => s + (st.dr[t] || 0), 0) / 3, drE = ELEM.reduce((s, t) => s + (st.dr[t] || 0), 0) / 5;
  const aura = st.auras.reduce((s, a) => s + (a.kind === 'regen' ? a.pct : 0.5), 0);
  const dps = (melee + ranged + spell + splash) / 10;
  return {
    hp, regen: st.hpRegen, dodge: Math.min(st.dodge / area, 200) / 100 * hp, drP: drP / 10 * hp, drE: drE / 10 * hp,
    melee: melee / 10, ranged: ranged / 10, spell: spell / 10, splash: splash / 10, control, power: dps * hp,
    speed: st.speed, aura, mana: st.maxMana / 100, burst: burst / 100, heat: (heat + stance) / 10,
  };
}
// A team: its starting creatures' numbers summed, its species, and its waiting points and heat.
function team(t) {
  const f = {};
  const add = (k, v) => { if (v) f[k] = (f[k] || 0) + v; };
  let heat = 0, wait = 0;
  for (const c of t.creatures) {
    if ((c.spot || 0) === 0) {
      const v = creature(c);
      for (const k in v) if (k !== 'heat') add(k, v[k]);
      heat += v.heat;
      add('s:' + c.species, 1);
    } else wait += E.placedCost(c) / 100;
  }
  add('wait', wait); add('heat', heat); add('heatwait', heat * wait);
  return f;
}
module.exports = { creature, team };
