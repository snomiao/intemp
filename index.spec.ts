import { expect, it } from "bun:test";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { randomUUID } from "node:crypto";
import intemp from "./index.ts";

async function withTemplate(text: string, run: (dir: string, out: string) => Promise<void>) {
  const dir = await mkdtemp(path.join(tmpdir(), "intemp-test-"));
  try {
    await writeFile(path.join(dir, "config.intemp.txt"), text);
    await run(dir, path.join(dir, "config.txt"));
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

it("inserts the response from the configured fetch", async () => {
  await withTemplate("${{https://fixture.invalid/message}}", async (dir, out) => {
    const fetchFixture = async (url: string) => {
      expect(url).toBe("https://fixture.invalid/message");
      return new Response("example");
    };
    await intemp({ dir, fetch: fetchFixture as typeof fetch });
    expect(await readFile(out, "utf8")).toBe("example");
  });
});

it("substitutes an environment variable", async () => {
  const key = "INTEMP_TEST_" + randomUUID().replaceAll("-", "");
  process.env[key] = "fixture";
  try {
    await withTemplate("${{ env." + key + " }}", async (dir, out) => {
      await intemp({ dir });
      expect(await readFile(out, "utf8")).toBe("fixture");
    });
  } finally {
    delete process.env[key];
  }
});

it("rejects a missing variable without creating the output", async () => {
  await withTemplate("${{INTEMP_MISSING_" + randomUUID() + "}}", async (dir, out) => {
    await expect(intemp({ dir })).rejects.toThrow();
    expect(await Bun.file(out).exists()).toBe(false);
  });
});
