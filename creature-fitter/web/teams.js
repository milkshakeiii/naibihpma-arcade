// Prebuilt fits and teams for the playtest: the example creatures from design/points-draft.md,
// arranged into cached opponent teams. Items are [itemId, size, slot type it sits in].
const CF_TEAMS = (() => {
  'use strict';
  const fits = {
    skirmisher: { label: 'Newt skirmisher', species: 'newt', items: [
      ['short_sword', '-', 'held'], ['slingshot', 'S', 'held'], ['cloak', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['reflexes', 'S', 'internal'], ['heart', 'S', 'internal']] },
    summoner: { label: 'Toad summoner', species: 'toad', items: [
      ['stance', 'M', 'held'], ['armor', 'M', 'worn'], ['water_amulet', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['heart', 'L', 'internal'], ['fervor', 'S', 'internal'], ['learning', '-', 'internal']] },
    caster: { label: 'Axolotl caster', species: 'axolotl', items: [
      ['shock_bolt', 'M', 'held'], ['frost_bolt', 'S', 'held'], ['cloak', 'S', 'worn'],
      ['spirit', 'S', 'internal'], ['heart', 'S', 'internal']] },
    stoker: { label: 'Axolotl stoker', species: 'axolotl', items: [
      ['staff', 'M', 'held'], ['frost_bolt', 'S', 'held'], ['cloak', 'S', 'worn'],
      ['spirit', 'S', 'internal'], ['heart', 'S', 'internal']] },
    firemage: { label: 'Salamander fire mage', species: 'salamander', items: [
      ['fireball', 'M', 'held'], ['fire_bolt', 'S', 'held'], ['shield', 'S', 'held'],
      ['frost_ward', 'S', 'worn'], ['cloak', 'S', 'worn'], ['armor', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['spirit', 'S', 'internal'], ['heart', 'M', 'internal'], ['focus', 'S', 'internal'], ['eyes', 'S', 'internal']] },
    duelist: { label: 'Frog duelist', species: 'frog', items: [
      ['rapier', '-', 'held'], ['short_sword', '-', 'held'], ['shield', 'S', 'held'],
      ['grips', 'M', 'worn'], ['feet', 'S', 'worn'],
      ['berserker_muscle', 'M', 'internal'], ['reflexes', 'M', 'internal'], ['heart', 'S', 'internal']] },
    flooder: { label: 'Olm mana flooder', species: 'olm', items: [
      ['mana_flood', 'L', 'held'], ['hold', 'M', 'worn'], ['cloak', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['spirit', 'S', 'internal'], ['deep_spirit', 'S', 'internal'], ['eyes', 'S', 'internal'],
      ['bravery', 'S', 'internal'], ['learning', '-', 'internal']] },
    wall: { label: 'Caecilian wall', species: 'caecilian', items: [
      ['greatsword', '-', 'worn'], ['armor', 'M', 'worn'], ['thick_skin', 'M', 'worn'], ['frost_ward', 'M', 'worn'],
      ['cloak', 'S', 'worn'], ['water_amulet', 'M', 'worn'],
      ['heart', 'L', 'internal'], ['bravery', 'M', 'internal'], ['spirit', 'S', 'internal'], ['eyes', 'S', 'internal'],
      ['training', '-', 'internal']] },
    spearfrog: { label: 'Frog spear', species: 'frog', items: [
      ['spear', 'L', 'held'], ['shield', 'S', 'held'],
      ['cloak', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['muscle', 'S', 'internal'], ['heart', 'S', 'internal'], ['reflexes', 'S', 'internal']] },
    furnace: { label: 'Toad furnace', species: 'toad', items: [
      ['stance', 'L', 'held'], ['armor', 'M', 'worn'], ['water_amulet', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['heart', 'L', 'internal'], ['learning', '-', 'internal'], ['reflexes', 'S', 'internal']] },
    archer: { label: 'Toad archer', species: 'toad', items: [
      ['bow', 'M', 'held'], ['shield', 'S', 'held'], ['armor', 'S', 'worn'], ['feet', 'S', 'worn'],
      ['heart', 'M', 'internal'], ['eyes', 'S', 'internal'], ['training', '-', 'internal']] },
  };
  const at = (key, spot) => Object.assign(JSON.parse(JSON.stringify(fits[key])), { spot });
  const rep = (n, key, spot) => Array.from({ length: n }, () => at(key, spot));
  const teams = [
    { name: 'Wide', blurb: 'A toad summoner and a swarm of cheap newts, most of them arriving later.', creatures: [
      at('summoner', 0), ...rep(4, 'skirmisher', 0), at('caster', 250), ...rep(3, 'skirmisher', 200),
      ...rep(3, 'skirmisher', 300), at('duelist', 600), ...rep(2, 'skirmisher', 600)] },
    { name: 'Tall', blurb: 'A caecilian wall and a summoner, then a fire mage, a flooder and a duelist.', creatures: [
      at('wall', 0), at('summoner', 0), at('firemage', 150), at('flooder', 250), at('duelist', 400)] },
    { name: 'Hot start', blurb: 'Staff-carrying stokers race the thermometer to bring the heavy hitters in fast.', creatures: [
      at('stoker', 0), at('stoker', 0), at('summoner', 0), at('skirmisher', 0),
      at('firemage', 120), at('wall', 220), at('duelist', 300)] },
    { name: 'Frog pond', blurb: 'Leaping frogs that never provoke, backed by toad archers.', creatures: [
      at('duelist', 0), at('spearfrog', 0), at('summoner', 0), at('archer', 0),
      at('duelist', 250), at('archer', 300), at('spearfrog', 400)] },
    { name: 'Spellbook', blurb: 'Casters and flooders arriving behind a summoner and a newt screen.', creatures: [
      at('summoner', 0), ...rep(2, 'skirmisher', 0), at('caster', 0),
      at('flooder', 150), at('firemage', 250), at('caster', 350), at('flooder', 450)] },
    { name: 'Furnace', blurb: 'Two toads in big summoning stances behind a caecilian; the heavy hitters wait high and cheap.', creatures: [
      at('furnace', 0), at('furnace', 0), at('wall', 0),
      at('firemage', 500), at('duelist', 600), at('archer', 700), at('wall', 750)] },
    { name: 'Kiln', blurb: 'One toad in a big summoning stance behind a newt screen; heavy hitters high on the thermometer.', creatures: [
      at('furnace', 0), at('skirmisher', 0), at('skirmisher', 0), at('skirmisher', 0),
      at('firemage', 450), at('wall', 600), at('duelist', 650), at('wall', 750)] },
  ];
  return { fits, teams };
})();
if (typeof module !== 'undefined') module.exports = CF_TEAMS;
