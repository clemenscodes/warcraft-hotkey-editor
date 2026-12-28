import { expect, test, type Locator, type Page } from "@playwright/test";

const DEEP = "rgb(26, 58, 92)";
const GOLD = "rgb(255, 206, 99)";

function commandGrid(page: Page): Locator {
  return page.locator(".grid-editor", {
    has: page.locator(".grid-heading", { hasText: "Command card" }),
  });
}

async function styleWithOverlays(tile: Locator, overlayClasses: string[]) {
  return tile.evaluate((painter, classes) => {
    const added: HTMLElement[] = [];
    for (const overlayClass of classes) {
      const overlay = document.createElement("div");
      overlay.className = overlayClass;
      painter.appendChild(overlay);
      added.push(overlay);
    }
    const parent = painter.parentNode!;
    const next = painter.nextSibling;
    parent.removeChild(painter);
    parent.insertBefore(painter, next);
    const host = painter.closest(".grid-editor-tile") as HTMLElement;
    const painterStyle = getComputedStyle(painter);
    const hostStyle = getComputedStyle(host);
    const result = {
      painterBorderColor: painterStyle.borderTopColor,
      painterBorderStyle: painterStyle.borderTopStyle,
      painterBorderWidth: painterStyle.borderTopWidth,
      painterRadius: painterStyle.borderTopLeftRadius,
      hostShadow: hostStyle.boxShadow,
    };
    for (const overlay of added) painter.removeChild(overlay);
    return result;
  }, overlayClasses);
}

function isTwoPx(width: string): boolean {
  return Math.round(parseFloat(width)) === 2;
}

function isRounded(radius: string): boolean {
  return parseFloat(radius) >= 5;
}

test.describe("Grid editor drag styling matches production", () => {
  function firstFilled(page: Page): Locator {
    return commandGrid(page).locator(".filled-tile").first();
  }
  function firstEmpty(page: Page): Locator {
    return commandGrid(page).locator(".empty-tile").first();
  }

  test.beforeEach(async ({ page }) => {
    await page.goto("/warcraft-hotkey-editor/");
    await page.locator(".unit-card").first().waitFor();
    await page.locator(".unit-card").first().click();
    await commandGrid(page).locator(".filled-tile").first().waitFor();
  });

  test("resting tiles are rounded with a 2px border like production", async ({ page }) => {
    for (const tile of [firstFilled(page), firstEmpty(page)]) {
      const style = await tile.evaluate((el) => {
        const cs = getComputedStyle(el);
        return { radius: cs.borderTopLeftRadius, width: cs.borderTopWidth };
      });
      expect(isRounded(style.radius)).toBe(true);
      expect(isTwoPx(style.width)).toBe(true);
    }
  });

  test("the lifted source tile is a rounded deep-blue dashed ghost", async ({ page }) => {
    const s = await styleWithOverlays(firstFilled(page), ["dragging-source-ghost"]);
    expect(s.painterBorderColor).toBe(DEEP);
    expect(s.painterBorderStyle).toBe("dashed");
    expect(isTwoPx(s.painterBorderWidth)).toBe(true);
    expect(isRounded(s.painterRadius)).toBe(true);
  });

  test("the lifted source stays hit-testable so it can be its own drop target", async ({ page }) => {
    const tile = firstFilled(page);
    await tile.scrollIntoViewIfNeeded();
    const found = await tile.evaluate((painter) => {
      const overlay = document.createElement("div");
      overlay.className = "dragging-source-ghost";
      painter.appendChild(overlay);
      const box = painter.getBoundingClientRect();
      const hit = document.elementFromPoint(
        Math.round(box.x + box.width / 2),
        Math.round(box.y + box.height / 2),
      );
      const host = hit && hit.closest(".grid-editor-tile");
      const expectedHost = painter.closest(".grid-editor-tile");
      painter.removeChild(overlay);
      return { hitTestable: !!host, matchesHost: host === expectedHost };
    });
    expect(found.hitTestable).toBe(true);
    expect(found.matchesHost).toBe(true);
  });

  test("the source lights up gold when it is the tile under the cursor", async ({ page }) => {
    const s = await styleWithOverlays(firstFilled(page), ["dragging-source-ghost", "drop-target-ring"]);
    expect(s.painterBorderColor).toBe(GOLD);
    expect(s.painterBorderStyle).toBe("dashed");
    expect(isTwoPx(s.painterBorderWidth)).toBe(true);
  });

  test("a filled target under the cursor gets a solid gold border, no ring", async ({ page }) => {
    const s = await styleWithOverlays(firstFilled(page), ["drop-target-ring"]);
    expect(s.painterBorderColor).toBe(GOLD);
    expect(s.painterBorderStyle).toBe("solid");
    expect(isTwoPx(s.painterBorderWidth)).toBe(true);
    expect(s.hostShadow).not.toContain("255, 206, 99");
  });
});

test.describe("Off-state position picker styling matches production", () => {
  const ANCHOR = ".hotkey-alternative-position-picker-grid-anchor";

  async function openPicker(page: Page): Promise<void> {
    await page.goto("/warcraft-hotkey-editor/?race=human&mode=melee&unit=hfoo");
    await page.locator(".filled-tile").first().waitFor();
    const control = page.locator('[aria-label="Edit off-state button position"]');
    const tiles = page.locator(".filled-tile");
    const count = await tiles.count();
    for (let index = 0; index < count; index += 1) {
      await tiles.nth(index).click();
      if (await control.count()) break;
    }
    await control.first().click();
    await page.locator(ANCHOR).waitFor();
  }

  async function pickerTargetStyle(page: Page, overlayClasses: string[]) {
    return page.locator(`${ANCHOR} .empty-tile`).first().evaluate((painter, classes) => {
      const added: HTMLElement[] = [];
      for (const overlayClass of classes) {
        const overlay = document.createElement("div");
        overlay.className = overlayClass;
        painter.appendChild(overlay);
        added.push(overlay);
      }
      const parent = painter.parentNode!;
      const next = painter.nextSibling;
      parent.removeChild(painter);
      parent.insertBefore(painter, next);
      const style = getComputedStyle(painter);
      const result = {
        style: style.borderTopStyle,
        width: style.borderTopWidth,
        color: style.borderTopColor,
        shadow: style.boxShadow,
        backgroundImage: style.backgroundImage,
      };
      for (const overlay of added) painter.removeChild(overlay);
      return result;
    }, overlayClasses);
  }

  test("empty targets are golden-dashed and non-target tiles are dimmed", async ({ page }) => {
    await openPicker(page);

    const emptyStyle = await page.locator(`${ANCHOR} .empty-tile`).first().evaluate((element) => {
      const style = getComputedStyle(element);
      return { style: style.borderTopStyle, width: style.borderTopWidth, color: style.borderTopColor };
    });
    expect(emptyStyle.style).toBe("dashed");
    expect(emptyStyle.width).toBe("2px");
    expect(emptyStyle.color).not.toBe("rgb(31, 74, 114)");

    const dimmed = page
      .locator(`${ANCHOR} .grid-editor-tile:not(:has(.draggable-marker)) .filled-tile`)
      .first();
    await expect(dimmed).toHaveCSS("opacity", "0.32");

    const button = page
      .locator(`${ANCHOR} .grid-editor-tile:has(.draggable-marker) .filled-tile`)
      .first();
    await expect(button).toHaveCSS("border-top-color", GOLD);
  });

  test("idle targets during a drag STAY golden-dashed, gaining only a soft glow", async ({
    page,
  }) => {
    await openPicker(page);
    const idle = await pickerTargetStyle(page, ["drop-target-overlay"]);
    expect(idle.style).toBe("dashed");
    expect(idle.width).toBe("2px");
    expect(idle.shadow).toContain("8px");
    expect(idle.shadow).not.toContain("14px");
  });

  test("the target under the cursor goes solid gold with the big glow", async ({ page }) => {
    await openPicker(page);
    const hovered = await pickerTargetStyle(page, ["drop-target-overlay", "drop-target-ring"]);
    expect(hovered.style).toBe("solid");
    expect(hovered.color).toBe(GOLD);
    expect(hovered.shadow).toContain("14px");
    expect(hovered.backgroundImage).toContain("gradient");
  });

  test("the lifted off button lights up gold when it is under the cursor", async ({ page }) => {
    await openPicker(page);
    const button = page.locator(`${ANCHOR} .grid-editor-tile:has(.draggable-marker)`).first();
    await button.scrollIntoViewIfNeeded();

    const hitTestable = await button.evaluate((host) => {
      const painter = host.querySelector(".filled-tile") as HTMLElement;
      const overlay = document.createElement("div");
      overlay.className = "dragging-source-ghost";
      painter.appendChild(overlay);
      const box = painter.getBoundingClientRect();
      const hit = document.elementFromPoint(
        Math.round(box.x + box.width / 2),
        Math.round(box.y + box.height / 2),
      );
      const found = !!(hit && hit.closest(".grid-editor-tile"));
      painter.removeChild(overlay);
      return found;
    });
    expect(hitTestable).toBe(true);

    const style = await button.evaluate((host) => {
      const painter = host.querySelector(".filled-tile") as HTMLElement;
      const added: HTMLElement[] = [];
      for (const overlayClass of ["dragging-source-ghost", "drop-target-ring"]) {
        const overlay = document.createElement("div");
        overlay.className = overlayClass;
        painter.appendChild(overlay);
        added.push(overlay);
      }
      const parent = painter.parentNode!;
      const next = painter.nextSibling;
      parent.removeChild(painter);
      parent.insertBefore(painter, next);
      const cs = getComputedStyle(painter);
      const result = { color: cs.borderTopColor, style: cs.borderTopStyle, shadow: cs.boxShadow };
      for (const overlay of added) painter.removeChild(overlay);
      return result;
    });
    expect(style.color).toBe(GOLD);
    expect(style.style).toBe("solid");
    expect(style.shadow).toContain("14px");
  });
});
