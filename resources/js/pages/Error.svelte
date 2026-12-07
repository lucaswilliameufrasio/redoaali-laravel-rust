<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    let { status, error }: { status?: number; error?: { status: number } } = $props();
    const code = $derived(status ?? error?.status ?? 500);
    const messages: Record<number, string> = {
        403: 'Acesso restrito',
        404: 'Página não encontrada',
        419: 'Sessão expirada',
        429: 'Muitas tentativas',
    };
    const heading = $derived(messages[code] ?? 'Página indisponível');
</script>

<Layout title={heading}>
    <section class="stack">
        <h1>{heading}</h1>
        <p>Código {code}. Volte ao início ou use o menu para continuar.</p>
        <div><Link class="button" href="/">Voltar ao início</Link></div>
    </section>
</Layout>
