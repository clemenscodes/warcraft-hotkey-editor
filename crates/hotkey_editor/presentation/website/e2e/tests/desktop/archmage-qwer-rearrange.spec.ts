import { expect, test, type Locator, type Page } from "@playwright/test";

const APP = "/warcraft-hotkey-editor/";
const LS_KEY = "warcraft-hotkey-editor.custom-keys";
const SECTION = "Command card";

interface GridCoordinate {
  col: number;
  row: number;
}

const SWAP_SEQUENCE: { from: GridCoordinate; to: GridCoordinate }[] = [
  { from: { col: 0, row: 0 }, to: { col: 0, row: 2 } },
  { from: { col: 1, row: 0 }, to: { col: 1, row: 2 } },
  { from: { col: 2, row: 0 }, to: { col: 2, row: 2 } },
  { from: { col: 3, row: 0 }, to: { col: 3, row: 2 } },
  { from: { col: 0, row: 1 }, to: { col: 3, row: 2 } },
  { from: { col: 0, row: 2 }, to: { col: 1, row: 2 } },
  { from: { col: 1, row: 2 }, to: { col: 2, row: 2 } },
  { from: { col: 2, row: 2 }, to: { col: 3, row: 2 } },
];

const EXPECTED_MOVES: { from: GridCoordinate; to: GridCoordinate }[] = [
  { from: { col: 0, row: 0 }, to: { col: 3, row: 2 } },
  { from: { col: 1, row: 0 }, to: { col: 0, row: 2 } },
  { from: { col: 2, row: 0 }, to: { col: 1, row: 2 } },
  { from: { col: 3, row: 0 }, to: { col: 0, row: 1 } },
  { from: { col: 0, row: 1 }, to: { col: 2, row: 2 } },
  { from: { col: 0, row: 2 }, to: { col: 0, row: 0 } },
  { from: { col: 1, row: 2 }, to: { col: 1, row: 0 } },
  { from: { col: 2, row: 2 }, to: { col: 2, row: 0 } },
  { from: { col: 3, row: 2 }, to: { col: 3, row: 0 } },
];

const EMPTY_CELLS: GridCoordinate[] = [
  { col: 1, row: 1 },
  { col: 2, row: 1 },
];

function cell(page: Page, coordinate: GridCoordinate): Locator {
  return page
    .locator(".grid-editor", {
      has: page.locator(".grid-heading", { hasText: SECTION }),
    })
    .locator(".grid-editor-tile")
    .nth(coordinate.row * 4 + coordinate.col);
}

function coordinateKey(coordinate: GridCoordinate): string {
  return `${coordinate.col},${coordinate.row}`;
}

async function labelAt(page: Page, coordinate: GridCoordinate): Promise<string | null> {
  const target = cell(page, coordinate);
  if ((await target.locator(".filled-tile").count()) === 0) return null;
  const icon = target.locator("img");
  if ((await icon.count()) > 0) return (await icon.getAttribute("alt"))?.trim() ?? null;
  const label = target.locator(".tile-label");
  if ((await label.count()) > 0) return (await label.textContent())?.trim() ?? null;
  return null;
}

async function objectIdAt(page: Page, coordinate: GridCoordinate): Promise<string> {
  const target = cell(page, coordinate);
  const label = await labelAt(page, coordinate);
  await target.click();
  const namePanel = page.locator(".ability-name");
  if (label) await expect(namePanel).toContainText(label);
  const idPanel = page.locator(".slot-object-code");
  await expect(idPanel).toBeVisible();
  return (await idPanel.textContent())?.trim() ?? "";
}

function fieldInSection(content: string, section: string, field: string): string | null {
  const lower = content.toLowerCase();
  const start = lower.indexOf(`[${section.toLowerCase()}]`);
  if (start === -1) return null;
  const end = lower.indexOf("[", start + 1);
  const chunk = end === -1 ? content.slice(start) : content.slice(start, end);
  const match = chunk.match(new RegExp(`${field}=([^\\r\\n]+)`, "i"));
  return match ? match[1].trim() : null;
}

async function applyDefaultTemplate(page: Page): Promise<void> {
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();

  const helpDialog = page.getByRole("dialog");
  if (await helpDialog.isVisible()) {
    await helpDialog.getByRole("button", { name: "Got it, don't show this again" }).click();
    await expect(helpDialog).toBeHidden();
  }

  await page.locator('[aria-label="Browse layout templates"]').click();
  await page
    .locator(".template-card", { hasText: "Default" })
    .click();
  await page.locator('[role="alertdialog"]').first().waitFor();
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();
}

async function selectArchmage(page: Page): Promise<void> {
  const archmage = page.locator(".unit-card").first();
  await expect(archmage).toContainText("Archmage");
  await archmage.click();
  await page.locator(".filled-tile").first().waitFor();
}

async function dragCell(
  page: Page,
  from: GridCoordinate,
  to: GridCoordinate,
): Promise<void> {
  const sourceBox = await cell(page, from).boundingBox();
  const targetBox = await cell(page, to).boundingBox();
  if (!sourceBox || !targetBox) {
    throw new Error(
      `drag tiles missing: ${coordinateKey(from)} -> ${coordinateKey(to)}`,
    );
  }
  const sourceX = sourceBox.x + sourceBox.width / 2;
  const sourceY = sourceBox.y + sourceBox.height / 2;
  const targetX = targetBox.x + targetBox.width / 2;
  const targetY = targetBox.y + targetBox.height / 2;
  await page.mouse.move(sourceX, sourceY);
  await page.mouse.down();
  await page.mouse.move(sourceX, sourceY + 8);
  await page.mouse.move(targetX, targetY, { steps: 4 });
  await page.mouse.up();
}

async function performSwaps(page: Page): Promise<void> {
  for (const swap of SWAP_SEQUENCE) {
    await dragCell(page, swap.from, swap.to);
  }
}

interface StuckCard {
  objectId: string;
  name: string;
  col: number;
  row: number;
}

async function stuckCards(page: Page): Promise<StuckCard[]> {
  return page.locator(".resolve-move-row-stuck").evaluateAll((cards) =>
    cards.map((card) => {
      const objectId = card.querySelector(".conflict-object-code")?.textContent?.trim() ?? "";
      const name = card.querySelector(".resolve-move-name")?.textContent?.trim() ?? "";
      const cells = Array.from(card.querySelectorAll(".resolve-mini-grid .mini-cell"));
      const stuckIndex = cells.findIndex((miniCell) => miniCell.classList.contains("collision"));
      return { objectId, name, col: stuckIndex % 4, row: Math.floor(stuckIndex / 4) };
    }),
  );
}

test("rearranging the Archmage command card into the QWER/ASDF/YXCV layout", async ({ page }) => {
  test.slow();
  await applyDefaultTemplate(page);
  await selectArchmage(page);

  for (const empty of EMPTY_CELLS) {
    expect(await labelAt(page, empty)).toBeNull();
  }

  const objectIdByStartCell = new Map<string, string>();
  const labelByStartCell = new Map<string, string>();
  for (const move of EXPECTED_MOVES) {
    const label = await labelAt(page, move.from);
    expect(label, `cell ${coordinateKey(move.from)} should be occupied before the rearrange`).not.toBeNull();
    labelByStartCell.set(coordinateKey(move.from), label!);
    objectIdByStartCell.set(coordinateKey(move.from), await objectIdAt(page, move.from));
  }

  for (const move of EXPECTED_MOVES) {
    const key = coordinateKey(move.from);
    test.info().annotations.push({
      type: "tile",
      description: `${labelByStartCell.get(key)} (${objectIdByStartCell.get(key)}) ${key} -> ${coordinateKey(move.to)}`,
    });
  }

  await performSwaps(page);

  for (const empty of EMPTY_CELLS) {
    expect(await labelAt(page, empty)).toBeNull();
  }

  for (const move of EXPECTED_MOVES) {
    const expectedLabel = labelByStartCell.get(coordinateKey(move.from));
    expect(
      await labelAt(page, move.to),
      `expected ${expectedLabel} at ${coordinateKey(move.to)}`,
    ).toBe(expectedLabel);
  }

  const stored = await page.evaluate((key) => localStorage.getItem(key), LS_KEY);
  expect(stored).not.toBeNull();
  for (const move of EXPECTED_MOVES) {
    const objectId = objectIdByStartCell.get(coordinateKey(move.from))!;
    expect(
      fieldInSection(stored!, objectId, "Buttonpos"),
      `${objectId} should be at ${coordinateKey(move.to)} in localStorage`,
    ).toBe(coordinateKey(move.to));
  }
});

test("rearranged layout resolves with no stuck build/root commands on the resolver", async ({
  page,
}) => {
  test.slow();
  await applyDefaultTemplate(page);
  await selectArchmage(page);
  await performSwaps(page);

  await page.locator('[aria-label="Resolve conflicts"]').click();
  await page.locator('.mobile-resolver').waitFor();

  const cards = await stuckCards(page);
  expect(
    cards,
    `expected no stuck moves, got: ${cards.map((card) => `${card.objectId}@${card.col},${card.row}`).join(", ")}`,
  ).toEqual([]);
});

test("applying the cascade clears every position collision, including toggle off-states", async ({
  page,
}) => {
  test.slow();
  await applyDefaultTemplate(page);
  await selectArchmage(page);
  await performSwaps(page);

  await page.locator('[aria-label="Resolve conflicts"]').click();
  await page.locator('.mobile-resolver').waitFor();
  await page.locator(".adoption-button", { hasText: /apply/i }).click();
  await page.locator('[role="alertdialog"]').filter({ hasText: "Cascade applied" }).waitFor();

  await page.goto(`${APP}collisions?kind=positions`);
  await page.locator(".collision-kind-navigation").waitFor();

  const crossCount = page
    .locator(".collision-kind-navigation button", { hasText: "Cross" })
    .locator(".collision-kind-tab-count");
  const intraCount = page
    .locator(".collision-kind-navigation button", { hasText: "Intra" })
    .locator(".collision-kind-tab-count");
  await expect(crossCount).toHaveText("0");
  await expect(intraCount).toHaveText("0");
});

test("a non-morph toggle's two positions coincide after applying a template", async ({ page }) => {
  await page.goto(APP);
  await page.locator(".unit-card").first().waitFor();
  const helpDialog = page.getByRole("dialog");
  if (await helpDialog.isVisible()) {
    await helpDialog.getByRole("button", { name: "Got it, don't show this again" }).click();
    await expect(helpDialog).toBeHidden();
  }

  await page.locator('[aria-label="Browse layout templates"]').click();
  await page
    .locator(".template-card", { hasText: "NEO (QWERTZ)" })
    .click();
  await page.locator('[role="alertdialog"]').first().waitFor();

  const stored = await page.evaluate((key) => localStorage.getItem(key), LS_KEY);
  expect(stored).not.toBeNull();
  const buttonpos = fieldInSection(stored!, "ACf2", "Buttonpos");
  const unbuttonpos = fieldInSection(stored!, "ACf2", "Unbuttonpos");
  expect(buttonpos).not.toBeNull();
  expect(
    unbuttonpos,
    `Frost Armor on-state (${unbuttonpos}) must coincide with its off-state (${buttonpos})`,
  ).toBe(buttonpos);
});
