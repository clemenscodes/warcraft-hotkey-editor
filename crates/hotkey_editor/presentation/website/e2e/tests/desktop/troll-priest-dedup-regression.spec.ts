import { expect, test, type Page } from "@playwright/test";

const APP = "/warcraft-hotkey-editor/";

async function applyTemplateAndCascade(page: Page): Promise<void> {
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();

  await page.locator('[aria-label="Browse layout templates"]').click();
  await page
    .locator(".template-card", { hasText: "Default" })
    .click();
  await page.locator('[role="alertdialog"]').first().waitFor();

  await page.locator('[aria-label="Resolve conflicts"]').click();
  await page.locator(".adoption-button", { hasText: /apply/i }).click();
  await page
    .locator('[role="alertdialog"]')
    .filter({ hasText: "Cascade applied" })
    .waitFor();
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();
}

async function pickUnit(
  page: Page,
  options: {
    race: string;
    query: string;
    cardText: string | RegExp;
    skipNavigate?: boolean;
  },
): Promise<void> {
  if (!options.skipNavigate) {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
  }
  await page.locator(`.race-tabs [class*="${options.race}-race-tab"]`).click();
  await page
    .locator(`.race-tabs .${options.race}-race-tab .active-accent:not([aria-hidden=true])`)
    .waitFor();
  await page.locator('input[type="search"]').fill(options.query);
  const card = page.locator(".unit-card").filter({ hasText: options.cardText });
  await card.first().waitFor();
  const selected = card.first().locator(".selected-unit-card-button");
  await expect(async () => {
    await card.first().click();
    await expect(selected).toBeVisible({ timeout: 1000 });
  }).toPass();
  await page.locator(".filled-tile").first().waitFor();
}

function commandCardSlotAlts(page: Page): Promise<string[]> {
  return page
    .locator(".grid-editor", {
      has: page.locator(".grid-heading", { hasText: "Command card" }),
    })
    .locator(".filled-tile img")
    .evaluateAll((nodes: Element[]) =>
      nodes
        .map((node) => node.getAttribute("alt"))
        .filter((alt): alt is string => Boolean(alt)),
    );
}

test.describe("Troll High Priest: balance overlay dedup regression", () => {
  test.beforeEach(async ({ page }) => {
    await applyTemplateAndCascade(page);
  });

  test("Forest Troll High Priest shows Abolish Magic exactly once after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nfsh",
      cardText: "Forest Troll High Priest",
      skipNavigate: true,
    });
    const alts = await commandCardSlotAlts(page);
    const abolishCount = alts.filter((alt) => alt === "Abolish Magic").length;
    expect(
      abolishCount,
      `Forest Troll High Priest must show Abolish Magic exactly once (tiles found: ${alts.join(", ")})`,
    ).toBe(1);
  });

  test("Ice Troll High Priest shows Abolish Magic and Frost Armor each exactly once after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nith",
      cardText: "Ice Troll High Priest",
      skipNavigate: true,
    });
    const alts = await commandCardSlotAlts(page);
    const abolishCount = alts.filter((alt) => alt === "Abolish Magic").length;
    const frostArmorCount = alts.filter((alt) => alt === "Frost Armor").length;
    expect(
      abolishCount,
      `Ice Troll High Priest must show Abolish Magic exactly once (tiles found: ${alts.join(", ")})`,
    ).toBe(1);
    expect(
      frostArmorCount,
      `Ice Troll High Priest must show Frost Armor exactly once (tiles found: ${alts.join(", ")})`,
    ).toBe(1);
  });
});
