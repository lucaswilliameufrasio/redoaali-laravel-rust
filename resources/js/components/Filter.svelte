<script lang="ts">
    import { Form, Link, usePage } from '@inertiajs/svelte';
    let { path, q, label }: { path: string; q: string; label: string } = $props();
    const page = usePage();
</script>

<Form class="row" action={path} method="get">
    <label>{label} <input name="q" type="search" defaultValue={q} maxlength="160" /></label>
    <button class="secondary" type="submit">Buscar</button>
    {#if q || page.url.includes('before=')}
        <Link href={path}>Limpar filtros</Link>
    {/if}
</Form>
