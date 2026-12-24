import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { Parabok } from "../src/api.ts";
import { whyText } from "../src/format.ts";

const root = path.resolve(import.meta.dirname, "../../..");

function binary(): string {
  if (process.env.PARABOK_BIN) return process.env.PARABOK_BIN;
  execFileSync("cargo", ["build", "-q", "--bin", "parabok"], { cwd: root, stdio: "inherit" });
  const meta = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
      cwd: root,
      encoding: "utf8",
    }),
  ) as { target_directory: string };
  return path.join(meta.target_directory, "debug", "parabok");
}

test("a missing executable is reported", async () => {
  const parabok = new Parabok({ binary: path.join(tmpdir(), "missing-parabok"), cwd: tmpdir() });
  await assert.rejects(() => parabok.campaigns());
});

test("the json cli serves frontier, lineage, diff, and recall", async () => {
  const repo = mkdtempSync(path.join(tmpdir(), "parabok-plugin-"));
  try {
    const parabok = new Parabok({ binary: binary(), cwd: repo });
    await parabok.init();
    await parabok.createCampaign("speed", ["tests_passed:higher", "latency_ms:lower"]);
    const source = path.join(repo, "seed-src");
    mkdirSync(path.join(source, "a"), { recursive: true });
    mkdirSync(path.join(source, "b"), { recursive: true });
    writeFileSync(path.join(source, "a", "one.txt"), "one\n");
    writeFileSync(path.join(source, "b", "two.txt"), "two\n");
    const seeded = await parabok.seed({
      campaign: "speed",
      path: source,
      premise: "baseline",
      agent: "test",
    });
    const workspace = path.join(repo, "work");
    await parabok.materialize(seeded.variant, workspace);
    writeFileSync(path.join(workspace, "a", "one.txt"), "one-v1\n");
    const faster = await parabok.record({ workspace, premise: "faster cache" });
    await parabok.score(faster.variant, "faster-1", ["tests_passed=10", "latency_ms=40"]);
    writeFileSync(path.join(workspace, "a", "one.txt"), "one-v2\n");
    const slower = await parabok.record({ workspace, premise: "slower cache" });
    await parabok.score(slower.variant, "slower-1", ["tests_passed=10", "latency_ms=50"]);

    const frontier = await parabok.frontier("speed");
    assert.deepEqual(
      frontier.variants.map((row) => row.claim),
      ["faster cache"],
    );
    assert.equal(frontier.variants[0]?.variant, faster.variant);

    const hits = await parabok.recall("speed", "faster");
    assert.equal(hits.hits.find((hit) => hit.variant === faster.variant)?.status, "on_frontier");

    const why = await parabok.why(faster.variant);
    assert.deepEqual(why.parents, [seeded.variant]);
    assert.equal(why.claim, "faster cache");
    assert.deepEqual(why.parent_claims, ["baseline"]);
    assert.match(whyText(why, "pt-BR"), /Veio de: baseline/);
    assert.doesNotMatch(whyText(why, "pt-BR"), /edge /);

    const compared = await parabok.compare(faster.variant, slower.variant);
    assert.equal(compared.dominance, "left");
    assert.equal(compared.left_claim, "faster cache");
    const directions = Object.fromEntries(compared.metrics.map((delta) => [delta.name, delta.direction]));
    assert.equal(directions.tests_passed, "higher");
    assert.equal(directions.latency_ms, "lower");
    assert.ok(compared.modified.includes("a/one.txt"));

    const diff = await parabok.fileDiff(faster.variant, slower.variant, "a/one.txt");
    assert.match(diff.diff, /- one-v1/);
    assert.match(diff.diff, /\+ one-v2/);
    assert.deepEqual(await parabok.campaigns(), ["speed"]);
  } finally {
    rmSync(repo, { recursive: true, force: true });
  }
});
