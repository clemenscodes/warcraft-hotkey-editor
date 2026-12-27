import { expect, test } from "@playwright/test";

const APP = "/warcraft-hotkey-editor/";

test.describe("Search ignores mode filter (melee/campaign)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
  });

  test("searching a campaign-only unit while in Melee mode still returns it", async ({ page }) => {
    await page.locator('input[type="search"]').fill("Demigod");
    await page.locator(".unit-card").filter({ hasText: "Demigod" }).first().waitFor();
  });

  test("clearing search in Melee mode does not show campaign units", async ({ page }) => {
    await page.locator('input[type="search"]').fill("Demigod");
    await page.locator(".unit-card").filter({ hasText: "Demigod" }).first().waitFor();
    await page.locator('input[type="search"]').clear();
    await expect(page.locator(".unit-card").filter({ hasText: "Demigod" })).toHaveCount(0);
  });
});

test.describe("Trailing-space narrows search to word boundary", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
  });

  test("'dark' matches both Dark Ranger and Altar of Darkness", async ({ page }) => {
    await page.locator('input[type="search"]').fill("dark");
    await expect(page).toHaveURL(/search_query=dark/);
    await page.locator(".unit-card").filter({ hasText: "Dark Ranger" }).first().waitFor();
    await page.locator(".unit-card").filter({ hasText: "Altar of Darkness" }).first().waitFor();
  });

  test("'dark ' (trailing space) matches Dark Ranger but not Altar of Darkness", async ({ page }) => {
    await page.locator('input[type="search"]').fill("dark ");
    await expect(page).toHaveURL(/search_query=dark/);
    await page.locator(".unit-card").filter({ hasText: "Dark Ranger" }).first().waitFor();
    await expect(page.locator(".unit-card").filter({ hasText: "Altar of Darkness" })).toHaveCount(0);
  });
});

test.describe("Fuzzy / subsequence search", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
  });

  // Footman is on screen before any search, so each test waits for the committed
  // query first; otherwise it would pass on the listing from before the search.
  test("'ft' lists the direct hits and leaves out the subsequence hit Footman", async ({ page }) => {
    await page.locator('input[type="search"]').fill("ft");
    await expect(page).toHaveURL(/search_query=ft/);
    await page.locator(".unit-card").filter({ hasText: "Tauren Chieftain" }).first().waitFor();
    await expect(page.locator(".unit-card").filter({ hasText: "Footman" })).toHaveCount(0);
  });

  test("'ftma' finds Footman (longer subsequence)", async ({ page }) => {
    await page.locator('input[type="search"]').fill("ftma");
    await expect(page).toHaveURL(/search_query=ftma/);
    await page.locator(".unit-card").filter({ hasText: "Footman" }).first().waitFor();
  });

  test("'dmhtr' finds Demon Hunter (subsequence across multiple words)", async ({ page }) => {
    await page.locator('input[type="search"]').fill("dmhtr");
    await page.locator(".unit-card").filter({ hasText: "Demon Hunter" }).first().waitFor();
  });
});

test.describe("Search ignores race filter (#23)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
  });

  test("searching a Human unit while Orc is selected still returns it", async ({ page }) => {
    await page.locator('.race-tabs [class*="orc-race-tab"]').click();
    await page.locator('.race-tabs .orc-race-tab .active-accent:not([aria-hidden=true])').waitFor();
    await page.locator('input[type="search"]').fill("Footman");
    await page.locator(".unit-card").filter({ hasText: "Footman" }).waitFor();
  });

  test("searching an Orc unit while Night Elf is selected still returns it", async ({ page }) => {
    await page.locator('.race-tabs [class*="nightelf-race-tab"]').click();
    await page.locator('.race-tabs .nightelf-race-tab .active-accent:not([aria-hidden=true])').waitFor();
    await page.locator('input[type="search"]').fill("Grunt");
    await page.locator(".unit-card").filter({ hasText: "Grunt" }).first().waitFor();
  });

  test("clearing the query restores the race-filtered list", async ({ page }) => {
    await page.locator('.race-tabs [class*="orc-race-tab"]').click();
    await page.locator('.race-tabs .orc-race-tab .active-accent:not([aria-hidden=true])').waitFor();
    const orcCount = await page.locator(".unit-card").count();

    await page.locator('input[type="search"]').fill("Footman");
    await page.locator(".unit-card").filter({ hasText: "Footman" }).waitFor();

    await page.locator('input[type="search"]').clear();
    await expect(page.locator(".unit-card")).toHaveCount(orcCount);
  });

  test("searching 'footman' does not return units whose name merely contains 'man' as a substring", async ({ page }) => {
    await page.locator('input[type="search"]').fill("footman");
    await expect(page).toHaveURL(/search_query=footman/);
    const cards = page.locator(".unit-card");
    await cards.first().waitFor();
    const count = await cards.count();
    for (let i = 0; i < count; i++) {
      const text = await cards.nth(i).textContent();
      expect(text?.toLowerCase()).toContain("footman");
    }
  });

  test("searching 'Footman' while Undead is selected returns results from Human race", async ({ page }) => {
    await page.locator('.race-tabs [class*="undead-race-tab"]').click();
    await page.locator('.race-tabs .undead-race-tab .active-accent:not([aria-hidden=true])').waitFor();
    await page.locator('input[type="search"]').fill("Footman");
    await page.locator(".unit-card").filter({ hasText: "Footman" }).first().waitFor();
    const count = await page.locator(".unit-card").count();
    expect(count).toBeGreaterThanOrEqual(1);
  });
});
