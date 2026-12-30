// Two real clients of the library, against the real Worker on this computer.
import assert from "node:assert/strict";
import { after, afterEach, before, test } from "node:test";
import { createTestHarness } from "wrangler";

globalThis.document = Object.assign(new EventTarget(), { visibilityState: "visible" });
globalThis.window = new EventTarget();
const { connect, newRoom } = await import("@ribeirolabs/multiplayer/client");

const harness = createTestHarness({
  workers: [{ configPath: new URL("./wrangler.jsonc", import.meta.url).pathname }],
});
let server;
before(async () => { server = (await harness.listen()).url.href; });
after(() => harness.close());

const entered = [];
function enter(code, name) {
  const player = connect({ server, code, name, gameVersion: 4 });
  entered.push(player);
  return player;
}
// Also after a failure: an open one keeps the process alive
afterEach(() => entered.splice(0).forEach((player) => player.close()));

async function until(check, what) {
  const end = Date.now() + 15_000;
  while (!check()) {
    if (Date.now() > end) assert.fail(`never happened: ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

async function start(mode, pairs) {
  const { code } = await newRoom(server);
  const ana = enter(code, "Ana");
  const bia = enter(code, "Bia");
  const both = [ana, bia];
  await until(() => both.every((p) => p.state().room?.seats.length === 2), "both in");
  const creator = both.find((p) => p.state().room.creator === p.state().room.you);
  creator.send({ type: "setup", mode, theme: "animals", pairs });
  await until(() => both.every((p) => p.state().view.setup?.theme === "animals"), "both see the choice");
  creator.send({ type: "start" });
  await until(() => both.every((p) => p.state().view.phase === "playing"), "started");
  return both;
}
const me = (p) => p.state().view.people.find(({ id }) => id === p.state().room.you);

/** Turns a card, and waits to see it. */
async function flip(player, card, trips) {
  const sent = performance.now();
  player.send({ type: "flip", card });
  await until(() => player.state().view.cards[card] !== null, `card ${card} shown`);
  trips?.push(performance.now() - sent);
  return player.state().view.cards[card];
}

test("points: in turns, on one board, to the end", async () => {
  const [ana, bia] = await start("points", 4);
  const known = new Map(); // what everyone has seen
  const whose = () => [ana, bia].find((p) => p.state().room.you === p.state().view.turn);
  const other = (p) => (p === ana ? bia : ana);

  const waiting = other(whose());
  waiting.send({ type: "flip", card: 0 });
  await new Promise((resolve) => setTimeout(resolve, 200));
  assert.ok(waiting.state().view.cards.every((card) => card === null), "not their turn");

  while (ana.state().view.phase === "playing") {
    const player = whose();
    const { found, turn, people } = player.state().view;
    const open = found.flatMap((done, card) => (done ? [] : [card]));
    const first = open.find((card) => !known.has(card)) ?? open[0];
    // The wrong pair may still be up: wait, so that seeing a card is news
    await until(() => player.state().view.cards.every((v, i) => v === null || found[i]), "hidden");
    known.set(first, await flip(player, first));
    await until(() => other(player).state().view.cards[first] === known.get(first), "both see it");
    const twin = open.find((card) => card !== first && known.get(card) === known.get(first));
    const second = twin ?? open.find((card) => card !== first && !known.has(card)) ?? open.find((card) => card !== first);
    player.send({ type: "flip", card: second });
    const total = people.reduce((sum, person) => sum + person.points, 0);
    await until(() => {
      const now = player.state().view;
      return now.turn !== turn || now.people.reduce((sum, p) => sum + p.points, 0) > total;
    }, "the pair is judged");
    known.set(second, player.state().view.cards[second] ?? known.get(second));
  }
  await until(() => bia.state().view.phase === "over", "over for both");
  const { people, winners, foundBy } = bia.state().view;
  for (const { id, points } of people) {
    assert.equal(foundBy.filter((by) => by === id).length, points * 2);
  }
  assert.equal(people[0].points + people[1].points, 4);
  assert.ok(winners.length >= 1);
});

test("time: both at once, on the same deck, the faster one wins", async () => {
  const [ana, bia] = await start("time", 6);
  await until(() => Date.now() + ana.state().clockOffset > ana.state().view.startsAt + 50, "countdown");

  const trips = [];
  const decks = [new Map(), new Map()];
  async function run(player, deck, thinking) {
    const cards = player.state().view.cards.length;
    for (let first = 0; first < cards; first++) {
      if (player.state().view.phase === "over") return;
      if (player.state().view.found[first]) continue;
      for (let second = first + 1; second < cards; second++) {
        const { found, phase } = player.state().view;
        if (phase === "over") return;
        if (found[first] || found[second]) continue;
        if (deck.has(first) && deck.has(second) && deck.get(first) !== deck.get(second)) continue;
        await until(() => player.state().view.cards.every((v, i) => v === null || found[i]), "hidden");
        deck.set(first, await flip(player, first, trips));
        deck.set(second, await flip(player, second, trips));
        await new Promise((resolve) => setTimeout(resolve, thinking));
      }
    }
  }
  // Bia may be waiting for a card when Ana ends the race
  run(bia, decks[1], 150).catch(() => {});
  await run(ana, decks[0], 0);
  await until(() => [ana, bia].every((p) => p.state().view.phase === "over"), "over for both");

  assert.ok(decks[1].size > 2);
  for (const [card, value] of decks[1]) assert.equal(value, decks[0].get(card), "the same card positions");
  const { winners } = ana.state().view;
  assert.deepEqual(winners, [me(ana).id]);
  assert.ok(me(ana).finishedMs > 0);
  assert.equal(me(bia).finishedMs, null);
  const before = bia.state().view.cards;
  bia.send({ type: "flip", card: before.indexOf(null) });
  await new Promise((resolve) => setTimeout(resolve, 200));
  assert.deepEqual(bia.state().view.found.filter(Boolean).length, me(bia).pairsFound * 2);
  assert.ok(bia.state().view.cards.filter(Boolean).length <= before.filter(Boolean).length, "no more flips");
  trips.sort((a, b) => a - b);
  console.log(`time: ${me(ana).finishedMs} ms, with ${me(bia).pairsFound} of 6 pairs for the other. A flip there and back, on this computer: ${trips[trips.length >> 1].toFixed(1)} ms`);
});

test("after a match: who accepts another, and who left", async () => {
  const [ana, bia] = await start("time", 2);
  const creator = [ana, bia].find((p) => p.state().room.creator === p.state().room.you);
  const guest = creator === ana ? bia : ana;
  const shown = () => creator.state().view.people.find(({ id }) => id === guest.state().room.you);
  await until(() => Date.now() + creator.state().clockOffset > creator.state().view.startsAt + 50, "countdown");
  const seen = [];
  for (let card = 0; card < 4; card++) {
    if (card === 2) await until(() => creator.state().view.cards.every((v, i) => v === null || creator.state().view.found[i]), "hidden");
    if (!creator.state().view.found[card]) seen[card] = await flip(creator, card);
  }
  for (const value of [0, 1]) {
    for (const card of seen.keys()) {
      if (seen[card] === value) creator.send({ type: "flip", card });
    }
  }
  await until(() => shown() && creator.state().view.phase === "over", "over");

  assert.equal(shown().ready, false);
  guest.send({ type: "ready", ready: true });
  await until(() => shown().ready, "the guest accepts");
  guest.leave();
  await until(() => shown().away && !shown().ready, "the guest left, and is still in the results");
});

for (const way of ["again", "straight away"]) {
  test(`left the results, and back during the next match: ${way}`, async () => {
    const { code } = await newRoom(server);
    const three = ["Ana", "Bia", "Leo"].map((name) => enter(code, name));
    await until(() => three.every((p) => p.state().room?.seats.length === 3), "three in");
    const creator = three.find((p) => p.state().room.creator === p.state().room.you);
    const guest = three.find((p) => p !== creator);
    const shown = () => creator.state().view.people.find(({ id }) => id === guest.state().room.you);
    const phase = (name) => until(() => creator.state().view.phase === name, name);
    async function finish() {
      const now = () => Date.now() + creator.state().clockOffset;
      await until(() => now() > creator.state().view.startsAt + 50, "countdown");
      // Two pairs: trying every two cards ends it
      for (let a = 0; a < 4; a++) {
        for (let b = a + 1; b < 4; b++) {
          creator.send({ type: "flip", card: a });
          creator.send({ type: "flip", card: b });
          await new Promise((resolve) => setTimeout(resolve, 700));
          if (creator.state().view.phase === "over") return;
        }
      }
    }

    creator.send({ type: "setup", mode: "time", theme: "animals", pairs: 2 });
    creator.send({ type: "start" });
    await phase("playing");
    await finish();
    await phase("over");
    guest.leave();
    await until(() => shown().away, "left");
    if (way === "again") {
      creator.send({ type: "again" });
      await phase("lobby");
    }
    creator.send({ type: "start" });
    await phase("playing");
    assert.equal(shown().playing, false);

    guest.retry();
    await until(() => creator.state().room.seats.every((seat) => seat.connected), "connected again");
    assert.equal(shown().away, false, "no longer shown as gone");
    await finish();
    await phase("over");
    creator.send({ type: "start" });
    await phase("playing");
    assert.equal(shown().playing, true, "plays the next one");
  });
}

test("spying: everyone sees it, once in a match, before the first card", async () => {
  const up = (p) => p.state().view.cards.filter((card) => card !== null).length;
  const can = (p) => p.state().view.canSpy;

  const both = await start("points", 4);
  const first = both.find(can);
  const other = both.find((p) => p !== first);
  other.send({ type: "spy" });
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.equal(up(first) + up(other), 0, "only on your turn");
  first.send({ type: "spy" });
  await until(() => up(first) === 8 && up(other) === 8, "both see all");
  const since = Date.now();
  // A lost connection: the same reveal, to the same end
  first.leave();
  first.retry();
  await until(() => first.state().link === "open" && first.state().room?.seats.every((s) => s.connected), "back");
  assert.equal(up(other), 8, "not cut short");
  first.send({ type: "flip", card: 0 });
  await until(() => up(first) === 0 && up(other) === 0, "hidden for both");
  const lasted = Date.now() - since;
  assert.ok(lasted > 2500 && lasted < 3500, `${lasted} ms`);
  first.send({ type: "spy" });
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.ok(!can(first) && !can(other) && up(first) === 0, "once");

  const [ana, bia] = await start("time", 4);
  ana.send({ type: "spy" });
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.equal(up(ana), 0, "not in the countdown");
  await until(() => Date.now() + ana.state().clockOffset > ana.state().view.startsAt + 50, "countdown");
  // Both at once: the second does nothing
  const pressed = Date.now();
  ana.send({ type: "spy" });
  bia.send({ type: "spy" });
  await until(() => up(ana) === 8 && up(bia) === 8, "both see all");
  assert.ok(!can(ana) && !can(bia));
  await until(() => up(ana) === 0 && up(bia) === 0, "hidden");
  assert.ok(Date.now() - pressed < 3500, "one look");

  const [leo, eva] = await start("time", 4);
  await until(() => Date.now() + leo.state().clockOffset > leo.state().view.startsAt + 50, "countdown");
  assert.ok(can(leo) && can(eva));
  await flip(leo, 0);
  eva.send({ type: "spy" });
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.ok(!can(leo) && !can(eva) && up(eva) === 0, "the first card came before");
});

test("two on one device and one on another, to the end", async () => {
  const { code } = await newRoom(server);
  const both = [enter(code, "Ana"), enter(code, "Bia")];
  await until(() => both.every((p) => p.state().room?.seats.length === 2), "both in");
  const ana = both.find((p) => p.state().room.creator === p.state().room.you);
  const bia = both.find((p) => p !== ana);
  ana.send({ type: "addLocal", name: "Leo" });
  await until(() => both.every((p) => p.state().view.people.length === 3), "three");
  ana.send({ type: "setup", mode: "points", theme: "animals", pairs: 6 });
  ana.send({ type: "start" });
  await until(() => bia.state().view.phase === "playing", "started");

  const known = new Map();
  const turns = new Set();
  while (ana.state().view.phase === "playing") {
    await until(() => ana.state().view.cards.every((v, i) => v === null || ana.state().view.found[i]), "hidden");
    const { people, turn, found } = ana.state().view;
    turns.add(people.find(({ id }) => id === turn).name);
    const device = turn === bia.state().room.you ? bia : ana;
    const open = found.flatMap((done, card) => (done ? [] : [card]));
    const first = open.find((card) => !known.has(card)) ?? open[0];
    known.set(first, await flip(device, first));
    const twin = open.find((card) => card !== first && known.get(card) === known.get(first));
    const second = twin ?? open.find((card) => card !== first && !known.has(card)) ?? open.find((card) => card !== first);
    device.send({ type: "flip", card: second });
    await until(() => {
      const now = ana.state().view;
      now.cards.forEach((value, card) => value !== null && known.set(card, value));
      return now.turn !== turn || now.found[second];
    }, "judged");
  }
  await until(() => bia.state().view.phase === "over", "over for both");
  assert.deepEqual([...turns].sort(), ["Ana", "Bia", "Leo"]);
  assert.equal(bia.state().view.people.reduce((sum, person) => sum + person.points, 0), 6);
});

test("four places", async () => {
  const { code } = await newRoom(server);
  // At once: the place saved by one would be taken by the next, as on one device
  const players = ["A", "B", "C", "D", "E"].map((name) => enter(code, name));
  await until(() => players.filter((p) => p.state().room?.seats.length === 4).length === 4, "four in");
  await until(() => players.some((p) => p.state().problem === "full"), "the fifth is stopped");
});

test("nonsense from a client is refused, and the room goes on", async () => {
  const [ana, bia] = await start("points", 2);
  const turn = [ana, bia].find((p) => p.state().room.you === p.state().view.turn);
  for (const action of [undefined, 7, { type: "flip", card: -1 }, { type: "flip", card: "0" }, { type: "win" }]) {
    turn.send({ type: "flip", card: 999 }); // clears the last problem, does nothing
    turn.send(action);
    await until(() => turn.state().problem === "bad-message", JSON.stringify(action));
  }
  await flip(turn, 0);
});
