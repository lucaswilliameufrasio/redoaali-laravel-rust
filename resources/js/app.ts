import { createInertiaApp, type ResolvedComponent } from '@inertiajs/svelte';
import '../css/app.css';

const pages = import.meta.glob<ResolvedComponent>('./pages/**/*.svelte', { eager: true });

void createInertiaApp({
    title: (title) => title ? `${title} | RedoaAli` : 'RedoaAli',
    resolve(name) {
        const page = pages[`./pages/${name}.svelte`];
        if (!page) {
            throw new Error(`Página não encontrada: ${name}`);
        }
        return page;
    },
});
