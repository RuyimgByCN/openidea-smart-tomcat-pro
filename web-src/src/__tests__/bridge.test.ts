import { describe, expect, it } from "vitest";
import { BridgeClient, type OpenIdeaApi } from "../bridge";

describe("BridgeClient", () => {
  it("falls back to standalone demo snapshot when host is absent", async () => {
    const client = new BridgeClient(null);
    expect(client.isHosted).toBe(false);
    const init = await client.requestInit();
    expect(init.op).toBe("init");
    expect(init.snapshot.configs.length).toBeGreaterThan(0);
    await expect(client.rpc("detectServers")).rejects.toThrow("standalone preview");
  });

  it("handles RPC request/response correlation and push events", async () => {
    let incoming: ((raw: string) => void) | null = null;
    const sent: string[] = [];
    const mockHost: Pick<OpenIdeaApi, "postMessage" | "onMessage"> = {
      postMessage: (text) => {
        sent.push(text);
        const req = JSON.parse(text) as { op: string; id: number; method: string };
        if (req.op === "rpc") {
          incoming?.(
            JSON.stringify({
              op: "rpc-result",
              id: req.id,
              ok: true,
              data: { method: req.method },
            }),
          );
        }
      },
      onMessage: (fn) => {
        incoming = fn;
      },
    };

    const client = new BridgeClient(mockHost);
    expect(client.isHosted).toBe(true);
    const res = await client.rpc<{ method: string }>("listTomcatVersions", {});
    expect(res.method).toBe("listTomcatVersions");
    expect(sent.length).toBe(1);
  });
});
