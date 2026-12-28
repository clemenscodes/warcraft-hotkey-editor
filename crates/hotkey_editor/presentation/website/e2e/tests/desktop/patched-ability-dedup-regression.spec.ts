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

function slotImg(
  page: Page,
  section: string,
  col: number,
  row: number,
): import("@playwright/test").Locator {
  return page
    .locator(".grid-editor", {
      has: page.locator(".grid-heading", { hasText: section }),
    })
    .locator(".grid-editor-tile")
    .nth(row * 4 + col)
    .locator(".filled-tile img");
}

test.describe("Balance-patch ability dedup regression", () => {
  test.beforeEach(async ({ page }) => {
    await applyTemplateAndCascade(page);
  });

  test("Death Knight: Animate Dead lands at command card (3,2) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "undead",
      query: "Udea",
      cardText: "Death Knight",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Command card", 3, 2)).toHaveAttribute(
      "alt",
      "Animate Dead",
    );
  });

  test("Banshee: Possession lands at command card (2,2) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "undead",
      query: "uban",
      cardText: "Banshee",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Command card", 2, 2)).toHaveAttribute(
      "alt",
      "Possession",
    );
  });

  test("Archer: Mount Hippogryph lands at command card (0,2) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "nightelf",
      query: "earc",
      cardText: "Archer",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Command card", 0, 2)).toHaveAttribute(
      "alt",
      "Mount Hippogryph",
    );
  });

  test("Hippogryph: Pick up Archer lands at command card (0,2) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "nightelf",
      query: "ehip",
      cardText: "Hippogryph",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Command card", 0, 2)).toHaveAttribute(
      "alt",
      "Pick up Archer",
    );
  });

  test("Fire Lord: Incinerate toggle (ANia) lands at command card (2,2) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nfir",
      cardText: "Firelord",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Command card", 2, 2)).toHaveAttribute(
      "alt",
      "Incinerate",
    );
  });

  test("Fire Lord: Incinerate passive (ANic) lands at research menu (2,0) after cascade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nfir",
      cardText: "Firelord",
      skipNavigate: true,
    });
    await expect(slotImg(page, "Research menu", 2, 0)).toHaveAttribute(
      "alt",
      "Incinerate",
    );
  });
});
