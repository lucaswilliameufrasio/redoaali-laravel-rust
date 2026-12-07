const fs = require('node:fs');
const path = require('node:path');
const { AxeBuilder } = require('@axe-core/playwright');

const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];

/**
 * Accessibility and layout findings collected across the journeys. Each screen is
 * scanned with axe (WCAG 2.2 AA), checked for horizontal overflow and, with
 * `keyboard`, walked with Tab to confirm every focused control shows a focus ring.
 */
class Audit {
    constructor(artifacts) {
        this.artifacts = artifacts;
        this.screens = [];
    }

    async check(page, name, { keyboard = false } = {}) {
        await page.waitForLoadState('networkidle');
        await page.evaluate(() => document.fonts.ready);
        const { violations } = await new AxeBuilder({ page }).withTags(TAGS).analyze();
        const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
        const focus = keyboard ? await unfocusable(page) : [];
        const viewport = page.viewportSize();
        this.screens.push({
            name,
            url: new URL(page.url()).pathname,
            viewport: `${viewport.width}x${viewport.height}`,
            violations: violations.map((violation) => ({
                id: violation.id,
                impact: violation.impact,
                help: violation.help,
                targets: violation.nodes.map((node) => node.target.join(' ')),
            })),
            overflow: overflow > 0 ? overflow : 0,
            focus,
        });
    }

    failures() {
        return this.screens.filter((screen) => screen.violations.length || screen.overflow || screen.focus.length);
    }

    report() {
        const file = path.join(this.artifacts, 'a11y.json');
        fs.writeFileSync(file, `${JSON.stringify(this.screens, null, 2)}\n`);
        const failures = this.failures();
        console.log(`A11Y: ${this.screens.length} telas auditadas (axe ${TAGS.join(', ')}); relatório em ${file}.`);
        for (const screen of failures) {
            console.error(`A11Y FALHA ${screen.name} (${screen.url}, ${screen.viewport})`);
            for (const violation of screen.violations) {
                console.error(`  axe ${violation.id} [${violation.impact}] ${violation.help}: ${violation.targets.join(' | ')}`);
            }
            if (screen.overflow) {
                console.error(`  overflow horizontal de ${screen.overflow}px`);
            }
            for (const target of screen.focus) {
                console.error(`  foco invisível em ${target}`);
            }
        }
        return failures.length === 0;
    }
}

async function unfocusable(page) {
    const missing = [];
    await page.evaluate(() => {
        document.activeElement?.blur();
        window.scrollTo(0, 0);
    });
    for (let step = 0; step < 25; step += 1) {
        await page.keyboard.press('Tab');
        const focused = await page.evaluate(() => {
            const element = document.activeElement;
            if (!element || element === document.body) {
                return null;
            }
            const style = getComputedStyle(element);
            const ring = style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
            const shadow = style.boxShadow !== 'none';
            const label = `${element.tagName.toLowerCase()} "${(element.textContent || element.getAttribute('aria-label') || element.getAttribute('name') || '').trim().slice(0, 40)}"`;
            return { label, visible: ring || shadow };
        });
        if (!focused) {
            break;
        }
        if (!focused.visible) {
            missing.push(focused.label);
        }
    }
    return [...new Set(missing)];
}

module.exports = { Audit };
