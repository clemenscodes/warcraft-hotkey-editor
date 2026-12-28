import { expect, test, type Page, type Locator } from "@playwright/test";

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

function commandCardCell(page: Page, column: number, row: number): Locator {
  return page
    .locator(".grid-editor", {
      has: page.locator(".grid-heading", { hasText: "Command card" }),
    })
    .locator(".grid-editor-tile")
    .nth(row * 4 + column);
}

test.describe("Balance overlay regression: undead/neutral abilities", () => {
  test("Maiden of Pain command card shows Shadow Strike and Life Drain", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "ndqp",
      cardText: "Maiden of Pain",
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts).toContain("Shadow Strike");
    expect(alts).toContain("Life Drain");
  });

  test("Arachnathid Earth-borer shows Envenomed Weapons and Shadow Strike", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nane",
      cardText: "Arachnathid Earth-borer",
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts).toContain("Envenomed Weapons");
    expect(alts).toContain("Shadow Strike");
  });

  test("Burrowed Barbed Arachnathid command card shows Unburrow", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nbnb",
      cardText: "Burrowed Barbed Arachnathid",
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts).toContain("Unburrow");
  });

  test("Barbed Arachnathid (merc, inEditor=0) is selectable and has Burrow", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "nanm",
      cardText: /Barbed Arachnathid/i,
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts).toContain("Burrow");
  });
});

test.describe("Base-only `.txt` data — overlay variants must not leak", () => {
  test("Goblin Merchant command card shows the base 11 sell items", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "neutral",
      query: "ngme",
      cardText: "Goblin Merchant",
    });
    const alts = await commandCardSlotAlts(page);
    const required = [
      "Scroll of Town Portal",
      "Boots of Speed",
      "Dust of Appearance",
      "Tome of Retraining",
      "Periapt of Vitality",
      "Circlet of Nobility",
      "Staff of Teleportation",
      "Potion of Lesser Invulnerability",
      "Scroll of Healing",
      "Scroll of Protection",
      "Potion of Invisibility",
    ];
    for (const itemName of required) {
      expect(alts, `missing sell item: ${itemName}`).toContain(itemName);
    }
    const overlay_only = [
      "Potion of Healing",
      "Potion of Mana",
      "Wand of Negation",
      "Gem of True Seeing",
    ];
    for (const item of overlay_only) {
      expect(
        alts,
        `melee_v0-only item leaked into base preset: ${item}`,
      ).not.toContain(item);
    }
  });

  test("Town Hall command card shows Peasant, Backpack research, and Keep upgrade", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "human",
      query: "htow",
      cardText: "Town Hall",
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts, "Town Hall must train Peasant").toContain("Peasant");
    expect(alts, "Town Hall must offer Backpack research (Rhpm)").toContain(
      "Backpack",
    );
    expect(alts, "Town Hall must offer Keep upgrade (hkee)").toContain("Keep");
  });

  test("Orc Barracks command card publishes the base tier-1 trains and researches", async ({
    page,
  }) => {
    await pickUnit(page, {
      race: "orc",
      query: "obar",
      cardText: "obar",
    });
    const alts = await commandCardSlotAlts(page);
    expect(alts).toContain("Grunt");
    expect(alts).toContain("Headhunter");
    expect(alts).toContain("Brute Strength");
    expect(alts).toContain("Troll Regeneration");
  });
});

