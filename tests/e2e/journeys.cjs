const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('playwright');

const launch = () =>
    process.env.E2E_BROWSER_WS
        ? chromium.connect(process.env.E2E_BROWSER_WS, { exposeNetwork: '<loopback>' })
        : chromium.launch();
const { Audit } = require('./audit.cjs');

const base = process.env.E2E_BASE_URL ?? 'http://127.0.0.1:8000';
const password = process.env.E2E_PASSWORD;
if (!password) {
    throw new Error('Defina E2E_PASSWORD com a senha das contas de teste.');
}
const adminEmail = process.env.E2E_ADMIN_EMAIL ?? 'admin@journey.test';
const artifacts = process.env.E2E_ARTIFACTS ?? path.join('storage', 'e2e');
fs.mkdirSync(artifacts, { recursive: true });

const audit = new Audit(artifacts);
const run = Date.now();
const donorName = `Feira do Tapajós ${run}`;
const beneficiaryName = `Cozinha Comunitária ${run}`;
const produce = `Banana prata ${run}`;
const donorEmail = `doador-${run}@journey.test`;
const beneficiaryEmail = `beneficiario-${run}@journey.test`;
const cnpj = (role) => `${role}${run}`;

async function visible(locator) {
    await locator.waitFor({ state: 'visible', timeout: 7000 });
}

async function login(page, email) {
    await page.goto(`${base}/login`);
    await page.getByLabel('E-mail', { exact: true }).fill(email);
    await page.getByLabel('Senha', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Entrar', exact: true }).click();
}

async function register(page, role, name, email) {
    await page.goto(`${base}/cadastrar`);
    await page.getByLabel('Tipo de conta').selectOption(role);
    await page.getByLabel('Organização', { exact: true }).fill(name);
    await page.getByLabel('Representante').fill('Pessoa de Teste');
    await page.getByLabel('CNPJ').fill(cnpj(role === 'doador' ? 2 : 3));
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Celular com DDD').fill('93912345678');
    await page.getByLabel('Senha', { exact: true }).fill(password);
    await page.getByLabel('Confirmar senha').fill(password);
    if (role === 'doador') {
        await page.getByLabel('Primeiro endereço de retirada').fill('Rua dos Barés, 15');
        await page.getByLabel('Tipo de local').fill('Feira');
    }
    await page.getByRole('button', { name: 'Enviar cadastro' }).click();
    await page.waitForURL('**/login');
    await login(page, email);
    await visible(page.getByText('Conta inativa. Aguarde a aprovação da administração.'));
}

async function toggle(page, card, label) {
    const saved = page.waitForResponse(
        (response) => response.request().method() === 'PATCH' && /\/admin\/listausuarios\/\d+$/.test(response.url()),
    );
    await card.getByRole('button', { name: label }).click();
    await saved;
}

async function shot(page, name) {
    await page.waitForLoadState('networkidle');
    await page.screenshot({ path: path.join(artifacts, `${name}.png`), fullPage: true });
}

async function main() {
    const browser = await launch();
    try {
        const open = async (viewport) => (await browser.newContext({ viewport })).newPage();
        const [admin, donor, beneficiary] = await Promise.all([
            open({ width: 1330, height: 850 }),
            open({ width: 1330, height: 850 }),
            open({ width: 390, height: 844 }),
        ]);
        for (const page of [admin, donor, beneficiary]) {
            page.on('pageerror', (error) => console.error('Browser:', error.message));
            page.on('response', (response) => {
                if (response.status() >= 400) {
                    console.error('HTTP', response.request().method(), new URL(response.url()).pathname, response.status());
                }
            });
        }

        await donor.goto(base);
        await visible(donor.getByRole('heading', { name: 'O que sobra na banca vira janta na mesa.' }));
        await shot(donor, '01-inicio');
        await audit.check(donor, 'inicio', { keyboard: true });
        await donor.getByRole('link', { name: 'Sobre' }).click();
        await visible(donor.getByRole('heading', { name: 'Sobre o RedoaAli' }));
        await audit.check(donor, 'sobre');
        await donor.goto(`${base}/cadastrar`);
        await audit.check(donor, 'cadastro', { keyboard: true });
        await beneficiary.goto(base);
        await audit.check(beneficiary, 'inicio-mobile', { keyboard: true });
        await beneficiary.goto(`${base}/login`);
        await audit.check(beneficiary, 'login-mobile', { keyboard: true });

        await register(donor, 'doador', donorName, donorEmail);
        await register(beneficiary, 'beneficiario', beneficiaryName, beneficiaryEmail);
        await login(admin, adminEmail);
        await visible(admin.getByRole('heading', { name: 'Administração', exact: true }));
        await audit.check(admin, 'admin-painel', { keyboard: true });
        await admin.getByRole('link', { name: 'Gerenciar usuários' }).click();
        await visible(admin.getByRole('heading', { name: donorName }));
        await audit.check(admin, 'admin-usuarios');
        for (const account of [donorName, beneficiaryName]) {
            const card = admin.locator('article').filter({ has: admin.getByRole('heading', { name: account }) });
            await toggle(admin, card, 'Ativar conta');
            await visible(card.getByRole('button', { name: 'Desativar conta' }));
        }
        console.log('ADMIN: abriu painel, listou e ativou as duas contas.');

        await login(donor, donorEmail);
        await donor.getByRole('link', { name: 'Endereços', exact: true }).click();
        await donor.getByLabel('Nome do local').fill('Box de retirada');
        await donor.getByLabel('Endereço', { exact: true }).fill('Travessa das Palmeiras, 20');
        await donor.getByLabel('Tipo de local').fill('Feira');
        await donor.getByLabel('Latitude (opcional)').fill('-2.438');
        await donor.getByLabel('Longitude (opcional)').fill('-54.699');
        await donor.getByRole('button', { name: 'Salvar endereço' }).click();
        const place = donor.locator('article').filter({ hasText: 'Box de retirada' });
        await visible(place);
        await place.getByRole('link', { name: 'Editar endereço' }).click();
        await visible(donor.getByRole('heading', { name: 'Editar endereço' }));
        await donor.getByLabel('Endereço', { exact: true }).fill('Travessa das Palmeiras, 22');
        await donor.getByRole('button', { name: 'Salvar endereço' }).click();
        await visible(place.getByText('Travessa das Palmeiras, 22', { exact: false }));
        await audit.check(donor, 'doador-enderecos');
        await donor.getByRole('link', { name: 'Meus produtos' }).click();
        await donor.getByRole('link', { name: 'Cadastrar produto' }).click();
        await visible(donor.getByRole('heading', { name: 'Cadastrar produto' }));
        await audit.check(donor, 'doador-cadastrar-produto', { keyboard: true });
        const now = new Date();
        const localDate = new Intl.DateTimeFormat('en-CA', {
            timeZone: 'America/Santarem',
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
        }).format(now);
        await donor.getByLabel('Nome do produto').fill(produce);
        await donor.getByLabel('Quantidade', { exact: true }).fill('3');
        await donor.getByLabel('Local de retirada').selectOption({ label: 'Box de retirada · Travessa das Palmeiras, 22' });
        await donor.getByLabel('Data de retirada').fill(localDate);
        await donor.getByLabel('Horário inicial').fill('00:00');
        await donor.getByLabel('Horário final').fill('23:59');
        await donor.getByLabel('Instruções de retirada').fill('Apresente o número da reserva no box.');
        await donor.getByRole('button', { name: 'Salvar produto' }).click();
        await visible(donor.getByRole('heading', { name: produce }));
        await audit.check(donor, 'doador-produtos');
        console.log('DOADOR: entrou, criou e editou endereço, cadastrou oferta na janela.');

        await login(beneficiary, beneficiaryEmail);
        const offer = beneficiary.locator('article').filter({ hasText: produce });
        await visible(offer);
        await audit.check(beneficiary, 'catalogo-mobile', { keyboard: true });
        await offer.getByRole('link', { name: 'Ver detalhes' }).click();
        await visible(beneficiary.getByRole('heading', { name: produce }));
        await audit.check(beneficiary, 'oferta-mobile');
        await beneficiary.getByRole('button', { name: 'Adicionar ao carrinho' }).click();
        await beneficiary.getByLabel('Quantidade', { exact: true }).fill('2');
        await beneficiary.getByRole('button', { name: 'Atualizar quantidade' }).click();
        await visible(beneficiary.getByText('2 no carrinho · 3 disponíveis'));
        await audit.check(beneficiary, 'carrinho-mobile', { keyboard: true });
        await beneficiary.getByRole('button', { name: 'Confirmar reserva' }).click();
        await beneficiary.waitForURL(/\/minhasreservas\/\d+$/);
        await visible(beneficiary.getByText('Apresente o número da reserva no box.'));
        const reservationId = Number(new URL(beneficiary.url()).pathname.split('/').at(-1));
        assert.ok(reservationId > 0);
        await shot(beneficiary, '03-beneficiario');
        await audit.check(beneficiary, 'reserva-mobile');
        await beneficiary.getByRole('link', { name: 'Minhas reservas', exact: true }).first().click();
        await visible(beneficiary.getByRole('heading', { name: `Reserva #${reservationId}` }));
        await audit.check(beneficiary, 'minhas-reservas-mobile');
        await beneficiary.goto(`${base}/perfil`);
        await audit.check(beneficiary, 'perfil-mobile', { keyboard: true });
        console.log(`BENEFICIÁRIO: reservou #${reservationId} com 2 unidades e consultou a retirada.`);

        await donor.getByRole('link', { name: 'Quem reservou', exact: true }).click();
        await visible(donor.getByText(beneficiaryEmail, { exact: true }));
        await visible(donor.getByRole('heading', { name: `${produce} · 2 un.` }));
        await shot(donor, '02-doador');
        await audit.check(donor, 'doador-quem-reservou');

        const donorDownload = donor.waitForEvent('download');
        await donor.getByRole('link', { name: 'Exportar CSV' }).click();
        const donorFile = await donorDownload;
        assert.match(donorFile.suggestedFilename(), /^redoaali-reservas.*\.csv$/);
        console.log(`DOADOR: exportou ${donorFile.suggestedFilename()} e viu o contato após a reserva.`);

        await admin.getByRole('link', { name: 'Administração', exact: true }).first().click();
        await visible(admin.locator('article').filter({ hasText: 'Nos últimos 7 dias' }));
        const adminDownload = admin.waitForEvent('download');
        await admin.getByRole('link', { name: 'Exportar reservas' }).click();
        const adminFile = await adminDownload;
        assert.match(adminFile.suggestedFilename(), /^redoaali-reservas-todas\.csv$/);
        await shot(admin, '04-admin');
        await audit.check(admin, 'admin-painel-com-reserva');
        await admin.getByRole('link', { name: 'Gerenciar produtos' }).click();
        const product = admin.locator('article').filter({ hasText: produce });
        await product.getByRole('link', { name: 'Editar produto' }).click();
        await visible(admin.getByRole('heading', { name: 'Editar produto' }));
        await audit.check(admin, 'admin-editar-produto');
        await admin.getByLabel('Nome do produto').fill(`${produce} editada`);
        await admin.getByRole('button', { name: 'Salvar produto' }).click();
        await visible(admin.getByRole('heading', { name: `${produce} editada` }));
        await product.getByRole('button', { name: 'Excluir produto' }).click();
        await product.waitFor({ state: 'detached' });
        await admin.goto(`${base}/admin/listausuarios`);
        const card = admin.locator('article').filter({ hasText: beneficiaryName });
        await toggle(admin, card, 'Desativar conta');
        await visible(card.getByRole('button', { name: 'Ativar conta' }));
        const denied = await beneficiary.goto(`${base}/minhasreservas`);
        assert.equal(denied?.status(), 403);
        await visible(beneficiary.getByRole('heading', { name: 'Acesso restrito' }));
        await audit.check(beneficiary, 'acesso-restrito-mobile');
        console.log('ADMIN: exportou, editou e excluiu oferta, desativou beneficiário e a sessão perdeu acesso.');
        console.log(`Jornadas concluídas. Capturas em ${artifacts}.`);
        assert.ok(audit.report(), 'A auditoria de acessibilidade encontrou falhas.');
    } finally {
        await browser.close();
    }
}

main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
});
