import { z } from "zod";

// Leaf module (zod only): shared by maps/api and multi/api. Keeping this
// out of maps/api breaks the maps ↔ multi import cycle, whose top-level
// schema uses hit TDZ "accessed before initialization" errors depending
// on bundle evaluation order.

export const remoteSourceSchema = z.enum(["bakkesPlugins", "lethamyr"]);
export type RemoteSource = z.infer<typeof remoteSourceSchema>;
