import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";

const APP = "/warcraft-hotkey-editor/";
const KEYS_STORAGE = "warcraft-hotkey-editor.custom-keys";
const LAYOUT_STORAGE = "warcraft-hotkey-editor.grid-layout";

// What release 2.0 wrote to localStorage after a cascade, a grid layout whose
// first letter is T, and the toggle for hotkeys on moves switched off.
const fixture = join(__dirname, "../../fixtures/storage.json.gz");
const stored: Record<string, string> = JSON.parse(gunzipSync(readFileSync(fixture)).toString());

function read(page: Page, key: string): Promise<string | null> {
  return page.evaluate((name) => localStorage.getItem(name), key);
}

test("the state a visitor stored with release 2.0 is still read", async ({ page, baseURL }) => {
  await page.route("**/stored-state", (route) => route.fulfill({ body: "" }));
  await page.goto(`${baseURL}/stored-state`);
  await page.evaluate((entries) => {
    for (const [key, text] of Object.entries(entries)) localStorage.setItem(key, text);
  }, stored);

  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();

  expect(await read(page, KEYS_STORAGE)).toBe(stored[KEYS_STORAGE]);
  expect(await read(page, LAYOUT_STORAGE)).toBe("TWERASDFZXCV");

  await page.locator('[aria-label="Edit global hotkey layout"]').click();
  await expect(page.locator(".layout-tile").nth(0)).toHaveText("T");
  await expect(
    page.locator('input[aria-label="Update hotkeys when moving abilities"]'),
  ).not.toBeChecked();
  await page.keyboard.press("Escape");
  await expect(page.locator(".grid-layout-editor-dialog-content")).toHaveCount(0);

  await page.locator(".undo-button button").click();
  await expect.poll(() => read(page, KEYS_STORAGE)).not.toBe(stored[KEYS_STORAGE]);
  await page.locator(".redo-button button").click();
  await expect.poll(() => read(page, KEYS_STORAGE)).toBe(stored[KEYS_STORAGE]);
});
