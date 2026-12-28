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

async function openResolvePlan(page: Page): Promise<void> {
  await page.goto(`${APP}resolve`);
  await page.locator('.mobile-resolver').waitFor();
  await page.locator(".section-navigation button").first().waitFor();
}

function breadcrumbs(page: Page) {
  return page.locator(".section-navigation button");
}

function breadcrumbByLabel(page: Page, label: string) {
  return page.locator(".section-navigation button", { hasText: label });
}

async function selectLastCategory(
  page: Page,
): Promise<{ slug: string; label: string }> {
  const last = breadcrumbs(page).last();
  const label = ((await last.locator(".resolve-section-tab-label").textContent()) ?? "").trim();
  await last.click();
  await expect(page).toHaveURL(/entry=/);
  const slug = new URL(page.url()).searchParams.get("entry") ?? "";
  return { slug, label };
}

test.describe("Resolve page move-category deep-linking", () => {
  test("the plan defaults to the first move category with no entry in the URL", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openResolvePlan(page);

    const tabs = breadcrumbs(page);
    expect(await tabs.count()).toBeGreaterThan(0);

    await expect(tabs.first()).toHaveAttribute("aria-current", "true");
    await expect(page).not.toHaveURL(/entry=/);
  });

  test("selecting a move category writes it to the URL and highlights it", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openResolvePlan(page);

    const { slug, label } = await selectLastCategory(page);
    await expect(page).toHaveURL(new RegExp(`entry=${slug}(&|$)`));
    await expect(breadcrumbByLabel(page, label)).toHaveAttribute(
      "aria-current",
      "true",
    );
  });

  test("a deep-linked move category is selected on load", async ({ page }) => {
    await applyDefaultTemplate(page);
    await openResolvePlan(page);

    const { slug, label } = await selectLastCategory(page);

    await page.goto(`${APP}resolve?entry=${slug}`);
    await expect(breadcrumbByLabel(page, label)).toHaveAttribute(
      "aria-current",
      "true",
    );
  });

  test("the selected move category survives leaving and returning via back", async ({
    page,
  }) => {
    await applyDefaultTemplate(page);
    await openResolvePlan(page);

    const { slug, label } = await selectLastCategory(page);
    await expect(page).toHaveURL(new RegExp(`entry=${slug}(&|$)`));

    await page.locator('.brand').click();
    await page.locator(".unit-card").first().waitFor();

    await page.goBack();
    await page.locator('.mobile-resolver').waitFor();
    await expect(page).toHaveURL(new RegExp(`entry=${slug}(&|$)`));
    await expect(breadcrumbByLabel(page, label)).toHaveAttribute(
      "aria-current",
      "true",
    );
  });
});
