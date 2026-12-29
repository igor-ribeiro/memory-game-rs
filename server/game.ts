import type { Game } from "@ribeirolabs/multiplayer";
import module from "../target/wasm32-unknown-unknown/release/room.wasm";

// The Rust rules as a game of the library. No rule belongs here.

type Rules = {
  memory: WebAssembly.Memory;
  alloc(length: number): number;
  release(at: number, length: number): void;
  call(at: number, length: number): bigint;
};
const load = () =>
  new WebAssembly.Instance(module).exports as unknown as Rules;
let rules = load();

function call(fn: string, args: object = {}): any {
  const input = new TextEncoder().encode(JSON.stringify({ fn, ...args }));
  try {
    const at = rules.alloc(input.length);
    new Uint8Array(rules.memory.buffer, at, input.length).set(input);
    const answer = rules.call(at, input.length);
    const start = Number(answer >> 32n);
    const length = Number(answer & 0xffffffffn);
    const output = new Uint8Array(rules.memory.buffer, start, length);
    const text = new TextDecoder().decode(output);
    rules.release(start, length);
    return JSON.parse(text);
  } catch (error) {
    rules = load(); // after a panic its memory can't be trusted
    throw error;
  }
}

const seedFrom = (random: () => number) =>
  Array.from({ length: 32 }, () => Math.floor(random() * 256));

type State = { phase: string }; // Rust owns the rest

export const game: Game<State, unknown, unknown> = {
  ...(call("config") as { version: number; maxSeats: number }),
  create: () => call("create"),
  inLobby: (state) => call("inLobby", { state }),
  players: (state) => call("players", { state }),
  readAction: (raw) => call("readAction", { raw: raw ?? null }),
  // `?? state`: the same object back means nothing happened
  act: (state, action, from, env) =>
    call("act", {
      state,
      action,
      from,
      now: env.now,
      seed: seedFrom(env.random),
    }) ?? state,
  seat: (state, event) => call("seat", { state, event }) ?? state,
  wakeAt: (state) => call("wakeAt", { state }),
  wake: (state, env) => call("wake", { state, now: env.now }),
  view: (state, to) => call("view", { state, to }),
};
