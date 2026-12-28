import { expect, test } from "@playwright/test";

const APP = "/warcraft-hotkey-editor/";

async function visibleUnitIds(page: any): Promise<string[]> {
  await page.locator(".unit-card").first().waitFor();
  const ids = await page
    .locator(".unit-card code")
    .evaluateAll((els: Element[]) => els.map((el) => el.textContent?.trim() ?? ""));
  return ids.filter((id: string) => id.length > 0);
}

async function browseRace(page: any, race: string) {
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();
  await page.locator(`.race-tabs [class*="${race}-race-tab"]`).click();
  await page.locator(`.race-tabs .${race}-race-tab .active-accent:not([aria-hidden=true])`).waitFor();
}

test.describe("Variant unit dedup (#27 upgrade-swaps + #28 tiers)", () => {
  test("Carrion Beetle tiers collapse to the strongest (ucs3), hiding ucs1/ucs2", async ({
    page,
  }) => {
    await browseRace(page, "undead");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("ucs3");
    expect(ids).not.toContain("ucs2");
    expect(ids).not.toContain("ucs1");
    expect(ids).toContain("ucsC");
    expect(ids).not.toContain("ucsB");
  });

  test("Orc upgrade-swap and summon tiers list only the strongest unit", async ({ page }) => {
    await browseRace(page, "orc");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("otbk");
    expect(ids).not.toContain("ohun");
    expect(ids).toContain("osp4");
    expect(ids).not.toContain("osp1");
    expect(ids).not.toContain("osp2");
    expect(ids).not.toContain("osp3");
  });

  test("Human Siege Engine collapses onto its barrage-upgraded form (hrtt), hiding hmtt", async ({
    page,
  }) => {
    await browseRace(page, "human");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("hrtt");
    expect(ids).not.toContain("hmtt");
  });

  test("heroes with duplicate ids list once, as the produced hero", async ({ page }) => {
    await browseRace(page, "neutral");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("Nalc");
    expect(ids).not.toContain("Nal2");
    expect(ids).not.toContain("Nal3");
    expect(ids).not.toContain("Nalm");
    expect(ids).toContain("Ntin");
    expect(ids).not.toContain("Nrob");
    const alchemistCards = page.locator(".unit-card", { hasText: "Alchemist" });
    await expect(alchemistCards).toHaveCount(1);
  });

  test("Clockwerk Goblin variants collapse to a single entry (ncgb), hiding ncg1/ncg2/ncg3", async ({
    page,
  }) => {
    await browseRace(page, "neutral");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("ncgb");
    expect(ids).not.toContain("ncg1");
    expect(ids).not.toContain("ncg2");
    expect(ids).not.toContain("ncg3");
    const clockwerkCards = page.locator(".unit-card", { hasText: "Clockwerk Goblin" });
    await expect(clockwerkCards).toHaveCount(1);
  });

  test("'All variants' expands the Clockwerk Goblin group to all four ids", async ({ page }) => {
    await browseRace(page, "neutral");
    await page.locator('.unit-list [aria-label="Filter"]').click();
    const allVariants = page
      .locator(".companion-switch", { hasText: "Separate variants" })
      .locator(".filter-switch");
    await allVariants.click();
    await expect(allVariants).toHaveAttribute("aria-pressed", "true");
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("ncg1");
    expect(ids).toContain("ncg2");
    expect(ids).toContain("ncg3");
    expect(ids).toContain("ncgb");
    const clockwerkCards = page.locator(".unit-card", { hasText: "Clockwerk Goblin" });
    await expect(clockwerkCards).toHaveCount(4);
  });

  test("searching a weaker variant surfaces its canonical, never the weaker id", async ({
    page,
  }) => {
    await page.goto(APP);
    await page.locator(".unit-card").first().waitFor();
    await page.locator('input[type="search"]').fill("osp1");
    await expect(page).toHaveURL(/search_query=osp1/);
    const ids = await visibleUnitIds(page);
    expect(ids).toContain("osp4");
    expect(ids).not.toContain("osp1");
  });
});
