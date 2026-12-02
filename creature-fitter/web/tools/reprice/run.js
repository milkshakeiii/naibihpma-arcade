// node run.js prices.json out.json N seed : N random battles across two workers.
const { Worker } = require('worker_threads');
const fs = require('fs');
const [pricesFile, out, N, seed] = process.argv.slice(2);
const prices = JSON.parse(fs.readFileSync(pricesFile, 'utf8'));
const W = 2, per = Math.ceil(+N / W);
Promise.all([...Array(W)].map((_, k) => new Promise((res, rej) => {
  const w = new Worker(__dirname + '/worker.js', { workerData: { prices, n: per, seed: +seed * 1000 + k } });
  w.on('message', res); w.on('error', rej);
}))).then((parts) => { const rows = parts.flat(); fs.writeFileSync(out, JSON.stringify(rows)); console.log('battles', rows.length); });
