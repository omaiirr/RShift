import { z } from "zod";

// Leaf module (zod only): shared by maps/api and multi/api. Keeping this
// out of multi/api breaks the maps ↔ multi import cycle, whose top-level
// schema uses hit TDZ "accessed before initialization" errors depending
// on bundle evaluation order.

export const launchIssueSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("bakkesBlocked"), smartAppControl: z.boolean() }),
  z.object({ kind: z.literal("bakkesMissing") }),
  z.object({ kind: z.literal("bakkesFailed"), detail: z.string() }),
  z.object({ kind: z.literal("epicNotOpened") }),
]);
export type LaunchIssue = z.infer<typeof launchIssueSchema>;
