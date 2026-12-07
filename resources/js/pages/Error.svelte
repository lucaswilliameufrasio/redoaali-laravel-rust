<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    let { status }: { status: number } = $props();
</script>

<Layout title="Página indisponível">
    <section class="stack">
        <h1>{status === 403 ? 'Acesso restrito' : status === 404 ? 'Página não encontrada' : 'Página indisponível'}</h1>
        <p>Código {status}. Volte ao início ou use o menu para continuar.</p>
        <div><Link class="button" href="/">Voltar ao início</Link></div>
    </section>
</Layout>
