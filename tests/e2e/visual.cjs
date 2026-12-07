const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('playwright');

const launch = () =>
    process.env.E2E_BROWSER_WS
        ? chromium.connect(process.env.E2E_BROWSER_WS, { exposeNetwork: '<loopback>' })
        : chromium.launch();
const { PNG } = require('pngjs');

const base = process.env.E2E_BASE_URL ?? 'http://127.0.0.1:8000';
const update = process.env.E2E_UPDATE_SNAPSHOTS === '1';
const baselines = path.join(__dirname, 'visual');
const artifacts = path.join(process.env.E2E_ARTIFACTS ?? path.join('storage', 'e2e'), 'visual');
const MAX_DIFF_RATIO = 0.002;

const viewports = [
    { name: '390', width: 390, height: 844 },
    { name: '360', width: 360, height: 800 },
];
const screens = [
    { name: 'inicio', path: '/' },
    { name: 'sobre', path: '/sobre' },
    { name: 'login', path: '/login' },
    { name: 'cadastro', path: '/cadastrar' },
    { name: 'nao-encontrado', path: '/pagina-que-nao-existe' },
];

async function capture(page, screen) {
    await page.goto(`${base}${screen.path}`);
    await page.waitForLoadState('networkidle');
    await page.evaluate(() => document.fonts.ready);
    return PNG.sync.read(await page.screenshot({ fullPage: true, animations: 'disabled', caret: 'hide' }));
}

function compare(pixelmatch, name, actual) {
    const file = path.join(baselines, `${name}.png`);
    if (update || !fs.existsSync(file)) {
        fs.writeFileSync(file, PNG.sync.write(actual));
        return { name, status: 'baseline' };
    }
    const expected = PNG.sync.read(fs.readFileSync(file));
    if (expected.width !== actual.width || expected.height !== actual.height) {
        fs.writeFileSync(path.join(artifacts, `${name}.actual.png`), PNG.sync.write(actual));
        return {
            name,
            status: 'failed',
            detail: `tamanho ${actual.width}x${actual.height}, esperado ${expected.width}x${expected.height}`,
        };
    }
    const diff = new PNG({ width: actual.width, height: actual.height });
    const changed = pixelmatch(expected.data, actual.data, diff.data, actual.width, actual.height, { threshold: 0.05 });
    const ratio = changed / (actual.width * actual.height);
    if (ratio > MAX_DIFF_RATIO) {
        fs.writeFileSync(path.join(artifacts, `${name}.actual.png`), PNG.sync.write(actual));
        fs.writeFileSync(path.join(artifacts, `${name}.diff.png`), PNG.sync.write(diff));
        return { name, status: 'failed', detail: `${(ratio * 100).toFixed(2)}% dos pixels mudaram` };
    }
    return { name, status: 'ok' };
}

async function main() {
    const { default: pixelmatch } = await import('pixelmatch');
    fs.mkdirSync(baselines, { recursive: true });
    fs.mkdirSync(artifacts, { recursive: true });
    const browser = await launch();
    const results = [];
    try {
        for (const viewport of viewports) {
            const context = await browser.newContext({
                viewport: { width: viewport.width, height: viewport.height },
                deviceScaleFactor: 1,
                isMobile: true,
                hasTouch: true,
                locale: 'pt-BR',
                timezoneId: 'America/Santarem',
                reducedMotion: 'reduce',
            });
            const page = await context.newPage();
            for (const screen of screens) {
                results.push(compare(pixelmatch, `${screen.name}-${viewport.name}`, await capture(page, screen)));
            }
            await context.close();
        }
    } finally {
        await browser.close();
    }
    for (const result of results) {
        const line = `VISUAL ${result.status.toUpperCase()} ${result.name}${result.detail ? `: ${result.detail}` : ''}`;
        (result.status === 'failed' ? console.error : console.log)(line);
    }
    if (results.some((result) => result.status === 'failed')) {
        console.error(`Diferenças em ${artifacts}. Se a mudança for intencional, rode com E2E_UPDATE_SNAPSHOTS=1.`);
        process.exitCode = 1;
    }
}

main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
});
