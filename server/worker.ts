import { createRoomObject, worker } from "@ribeirolabs/multiplayer/server";
import { game } from "./game";

export default worker;

export class Room extends createRoomObject(game) {}
