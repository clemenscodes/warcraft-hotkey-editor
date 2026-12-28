import { expect, test, type Page } from "@playwright/test";

const APP = "/warcraft-hotkey-editor/";

async function applyDefaultTemplate(page: Page): Promise<void> {
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();
  await page.locator('[aria-label="Browse layout templates"]').click();
  await page
    .locator(".template-card", { hasText: "Default" })
    .click();
  await page.locator('[role="alertdialog"]').first().waitFor();
}

async function openCollisionKind(page: Page, kind: string): Promise<void> {
  await page.goto(`${APP}collisions?kind=${kind}`);
  await page.locator(`.${kind}-content`).waitFor();
  await page.locator(".collision-card").first().waitFor();
}

function collisionCards(page: Page) {
  return page.locator(".collision-card");
}

function collisionBreadcrumb(page: Page, label: string) {
  return page.locator(".collision-kind-navigation button", { hasText: label });
}

async function selectedEntry(page: Page): Promise<string> {
  const entry = new URL(page.url()).searchParams.get("entry");
  expect(entry, "expected an ?entry= param after selecting a card").not.toBeNull();
  return entry as string;
}

test.describe("Collision page entry deep-linking", () => {
  test("selecting an entry deep-links it and back-from-editor restores it", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openCollisionKind(page, "unit-positions");

    const cards = collisionCards(page);
    expect(await cards.count()).toBeGreaterThan(3);
    const targetCard = cards.nth(3);

    await targetCard.click();
    await expect(page).toHaveURL(/entry=/);
    const target = await selectedEntry(page);
    await expect(targetCard.locator(".selected-collision-card-button")).toBeVisible();

    await page.locator(".subject-unit").click();
    await expect(page).not.toHaveURL(/\/collisions/);
    await expect(page.locator(".filled-tile").first()).toBeVisible();

    await page.goBack();
    const restored = new URL(page.url());
    expect(restored.searchParams.get("kind")).toBe("unit-positions");
    expect(restored.searchParams.get("entry")).toBe(target);
    await expect(
      collisionCards(page).nth(3).locator(".selected-collision-card-button"),
    ).toBeVisible();
  });

  test("each collision tab remembers its own selected entry", async ({ page }) => {
    await applyDefaultTemplate(page);
    await openCollisionKind(page, "unit-positions");

    const unitPositionCards = collisionCards(page);
    expect(await unitPositionCards.count()).toBeGreaterThan(3);
    const unitPositionCard = unitPositionCards.nth(3);
    await unitPositionCard.click();
    await expect(page).toHaveURL(/entry=/);
    const unitPositionTarget = await selectedEntry(page);
    await expect(
      unitPositionCard.locator(".selected-collision-card-button"),
    ).toBeVisible();

    await collisionBreadcrumb(page, "Hotkey").click();
    await collisionCards(page).first().waitFor();
    const hotkeyCards = collisionCards(page);
    expect(await hotkeyCards.count()).toBeGreaterThan(3);
    const hotkeyCard = hotkeyCards.nth(3);
    await hotkeyCard.click();
    await expect(page).toHaveURL(/entry=/);
    await expect(
      hotkeyCard.locator(".selected-collision-card-button"),
    ).toBeVisible();

    await collisionBreadcrumb(page, "Intra").click();
    await expect(
      collisionCards(page).nth(3).locator(".selected-collision-card-button"),
    ).toBeVisible();
    const backUrl = new URL(page.url());
    expect(backUrl.searchParams.get("kind")).toBe("unit-positions");
    expect(backUrl.searchParams.get("entry")).toBe(unitPositionTarget);

    await collisionBreadcrumb(page, "Hotkey").click();
    await expect(
      collisionCards(page).nth(3).locator(".selected-collision-card-button"),
    ).toBeVisible();
  });

  test("a deep-linked entry far down the list is selected", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openCollisionKind(page, "unit-positions");

    const cards = collisionCards(page);
    const count = await cards.count();
    expect(count).toBeGreaterThan(20);
    const lastCard = cards.nth(count - 1);

    await lastCard.click();
    await expect(page).toHaveURL(/entry=/);
    const target = await selectedEntry(page);

    await page.goto(
      `${APP}collisions?kind=unit-positions&entry=${encodeURIComponent(target)}`,
    );
    await expect(
      collisionCards(page).nth(count - 1).locator(".selected-collision-card-button"),
    ).toBeVisible();
  });

  test("a position island selection survives navigating into a unit and back", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openCollisionKind(page, "positions");

    const cards = collisionCards(page);
    expect(await cards.count()).toBeGreaterThan(2);
    const targetCard = cards.nth(2);

    await targetCard.click();
    await expect(targetCard.locator(".selected-collision-card-button")).toBeVisible();
    await expect(page).toHaveURL(/entry=/);

    await page.locator(".island-conflict-unit").first().click();
    await expect(page.locator(".filled-tile").first()).toBeVisible();

    await page.goBack();
    await expect(
      collisionCards(page).nth(2).locator(".selected-collision-card-button"),
    ).toBeVisible();
  });
});
