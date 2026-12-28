import { defineConfig, devices } from "@playwright/test";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

const staticDir = process.env["STATIC_DIR"];
const staticBasePath = process.env["STATIC_BASE_PATH"] ?? "";
const serverScript = join(__dirname, "server.mjs");
const port = process.env["E2E_PORT"] ?? "8124";
const baseUrl = process.env["BASE_URL"] ?? `http://localhost:${port}`;

const onboardingSuppressedState = {
  cookies: [],
  origins: [
    {
      origin: baseUrl,
      localStorage: [
        { name: "warcraft-hotkey-editor.onboarding-seen", value: "true" },
      ],
    },
  ],
};

interface Band {
  name: string;
  viewport: { width: number; height: number };
}

const bands: Band[] = [
  { name: "phone", viewport: { width: 375, height: 812 } },
  { name: "tablet", viewport: { width: 900, height: 1200 } },
  { name: "laptop", viewport: { width: 1600, height: 900 } },
  { name: "desktop", viewport: { width: 1920, height: 1080 } },
  { name: "wide_desktop", viewport: { width: 2560, height: 1440 } },
  { name: "widest_desktop", viewport: { width: 3840, height: 2160 } },
];

const ciChromiumArgs = [
  "--no-sandbox",
  "--disable-setuid-sandbox",
  "--disable-dev-shm-usage",
  "--no-zygote",
];

interface Browser {
  name: string;
  use: Record<string, unknown>;
  timeout: number;
  actionTimeout: number;
  navigationTimeout: number;
}

const parallelBudget = { timeout: 45_000, actionTimeout: 15_000, navigationTimeout: 30_000 };
const webkitBudget = { timeout: 60_000, actionTimeout: 20_000, navigationTimeout: 40_000 };

const mesa = process.env["PLAYWRIGHT_MESA"];
const webkitLaunchOptions = mesa
  ? {
      env: {
        ...process.env,
        __EGL_VENDOR_LIBRARY_FILENAMES: `${mesa}/share/glvnd/egl_vendor.d/50_mesa.json`,
        LIBGL_DRIVERS_PATH: `${mesa}/lib/dri`,
        GBM_BACKENDS_PATH: `${mesa}/lib/gbm`,
      },
    }
  : {};

const browsers: Browser[] = [
  {
    name: "chromium",
    use: {
      ...devices["Desktop Chrome"],
      launchOptions: { args: process.env["CI"] ? ciChromiumArgs : [] },
    },
    ...parallelBudget,
  },
  { name: "firefox", use: { ...devices["Desktop Firefox"] }, ...parallelBudget },
  { name: "webkit", use: { ...devices["Desktop Safari"], launchOptions: webkitLaunchOptions }, ...webkitBudget },
];

const testsRoot = join(__dirname, "tests");

function bandHasSpecs(band: string): boolean {
  const dir = join(testsRoot, band);
  if (!existsSync(dir)) {
    return false;
  }
  const entries = readdirSync(dir, { recursive: true });
  return entries.some((entry) => entry.toString().endsWith(".spec.ts"));
}

const projects = bands
  .filter((band) => bandHasSpecs(band.name))
  .flatMap((band) =>
    browsers.map((browser) => ({
      name: `${band.name}-${browser.name}`,
      testDir: join("./tests", band.name),
      timeout: browser.timeout,
      use: {
        ...browser.use,
        viewport: band.viewport,
        actionTimeout: browser.actionTimeout,
        navigationTimeout: browser.navigationTimeout,
      },
    })),
  );

export default defineConfig({
  globalSetup: "./global-setup.ts",
  testDir: "./tests",
  outputDir: "./test-results",
  fullyParallel: true,
  forbidOnly: !!process.env["CI"],
  retries: 0,
  workers: 8,
  timeout: 5_000,
  expect: { timeout: 15_000 },
  reporter: [
    ["list"],
    ["html", { open: "never", outputFolder: "./playwright-report" }],
  ],
  use: {
    baseURL: baseUrl,
    storageState: onboardingSuppressedState,
    actionTimeout: 1000,
    navigationTimeout: 5_000,
    trace: "on-first-retry",
  },
  projects,
  webServer: staticDir
    ? {
        command: `node ${serverScript} ${staticDir} ${port} ${staticBasePath}`,
        port: Number(port),
        timeout: 5_000,
        reuseExistingServer: true,
        stdout: "ignore",
        stderr: "pipe",
      }
    : {
        command: `dx serve --package hotkey_editor_presentation_website --platform web --port ${port}`,
        port: Number(port),
        timeout: 10 * 60 * 1000,
        reuseExistingServer: true,
        stdout: "ignore",
        stderr: "ignore",
      },
});
