/// <reference types="node" />
import { describe, expect, it } from "vitest";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import process from "node:process";

/* dockyard.maxsueleinstein.dev is the `site/` folder, served by Cloudflare
 * Pages with no build. The product page moved to the portfolio
 * (maxsueleinstein.dev/dockyard/), so the subdomain only answers with a
 * permanent redirect there. Nothing the app needs lives on it: downloads and
 * the signed updater manifest are on GitHub Releases, and the privacy policy
 * the Google consent screen shows is maxsueleinstein.dev/dockmax/privacidade/. */

const root = (path: string) => resolve(process.cwd(), path);
const TARGET = "https://maxsueleinstein.dev/dockyard/";

/** The `_redirects` rules: [source, destination, status], comments out. */
const rules = () =>
  readFileSync(root("site/_redirects"), "utf8")
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split(/\s+/));

describe("the dockyard.maxsueleinstein.dev redirect", () => {
  it("sends every path to the page in the portfolio with a 301", () => {
    expect(rules()).toEqual([["/*", TARGET, "301"]]);
  });

  it("serves nothing else, so no old page answers in place of the rule", () => {
    expect(readdirSync(root("site")).sort()).toEqual([
      "_redirects",
      "index.html",
    ]);
  });

  it("keeps only a fallback page that points to the same place", () => {
    const page = new DOMParser().parseFromString(
      readFileSync(root("site/index.html"), "utf8"),
      "text/html",
    );
    const attr = (selector: string, name: string) =>
      page.querySelector(selector)?.getAttribute(name);
    expect(attr('meta[http-equiv="refresh"]', "content")).toBe(
      `0; url=${TARGET}`,
    );
    expect(attr('link[rel="canonical"]', "href")).toBe(TARGET);
    expect(attr('meta[name="robots"]', "content")).toBe("noindex");
  });

  it("leaves the updater out of it: the manifest is on GitHub Releases", () => {
    const conf = JSON.parse(
      readFileSync(root("src-tauri/tauri.conf.json"), "utf8"),
    ) as { plugins: { updater: { endpoints: string[] } } };
    for (const endpoint of conf.plugins.updater.endpoints) {
      expect(endpoint).toMatch(
        /^https:\/\/github\.com\/maxeinstein-dev\/Dockyard\/releases\//,
      );
    }
  });

  it("is where the README sends people", () => {
    expect(existsSync(root("README.md"))).toBe(true);
    const readme = readFileSync(root("README.md"), "utf8");
    expect(readme).toContain(TARGET);
    expect(readme).not.toContain("https://dockyard.maxsueleinstein.dev");
  });
});
