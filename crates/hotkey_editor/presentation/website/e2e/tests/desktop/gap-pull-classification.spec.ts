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

async function openResolveSection(page: Page, slug: string): Promise<void> {
  await page.goto(`${APP}resolve?entry=${slug}`);
  await page.locator('.mobile-resolver').waitFor();
}

const ACFR = /^ACfr$/;

test.describe("Cascade plan move classification", () => {
  test("a same-row reflow (ACfr) is listed under Gap pulls", async ({ page }) => {
    await applyDefaultTemplate(page);
    await openResolveSection(page, "gap-pulls");

    await expect(
      page.locator(".section-navigation button", { hasText: "Gap pulls" }),
    ).toHaveAttribute("aria-current", "true");

    const gapPulls = page.locator(".resolve-pager");
    await expect(gapPulls).toBeVisible();
    await expect(
      gapPulls.locator("code.object-code", { hasText: ACFR }),
    ).toHaveCount(1);
  });

  test("ACfr is never listed under Spills", async ({ page }) => {
    await applyDefaultTemplate(page);
    await openResolveSection(page, "spills");

    const spills = page.locator(".resolve-pager");
    await expect(spills).toBeVisible();
    await expect(
      spills.locator("code.object-code", { hasText: ACFR }),
    ).toHaveCount(0);
  });
});
