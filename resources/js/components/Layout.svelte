<script lang="ts">
    import { Form, Link, usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    type Viewer = { business_name: string; role: number; active: boolean };
    let { title, children }: { title: string; children: Snippet } = $props();
    const page = usePage<{ user?: Viewer }>();
    const viewer = $derived(page.props.user);
    const errors = $derived(Object.values(page.props.errors ?? {}).flat());
</script>

<svelte:head><title>{title} | RedoaAli</title></svelte:head>
<a class="skip" href="#conteudo">Ir para o conteúdo</a>
<header class="top">
    <div class="wrap">
        <Link class="brand" href="/"><img src="/redoaali.svg" alt="" />RedoaAli</Link>
        <nav aria-label="Principal">
            <Link href="/sobre">Sobre</Link>
            {#if viewer?.active}
                {#if viewer.role === 1}
                    <Link href="/admin">Administração</Link>
                {:else if viewer.role === 2}
                    <Link href="/produtos">Meus produtos</Link>
                    <Link href="/enderecos">Endereços</Link>
                    <Link href="/quemreservou">Quem reservou</Link>
                {:else if viewer.role === 3}
                    <Link href="/produtosdisponiveis">Ofertas</Link>
                    <Link href="/carrinho">Carrinho</Link>
                    <Link href="/minhasreservas">Minhas reservas</Link>
                {/if}
                <Link href="/perfil">Perfil</Link>
            {/if}
            {#if viewer}
                <Form action="/logout" method="post">
                    <button type="submit">Sair</button>
                </Form>
            {:else}
                <Link href="/login">Entrar</Link>
            {/if}
        </nav>
    </div>
</header>
<main id="conteudo" class="wrap">
    {#if typeof page.flash.notice === 'string'}
        <p class="notice" role="status">{page.flash.notice}</p>
    {/if}
    {#if errors.length}
        <ul class="errors" role="alert">
            {#each errors as error}
                <li>{error}</li>
            {/each}
        </ul>
    {/if}
    {@render children()}
</main>
<footer><div class="wrap">RedoaAli · Rede local de doação de alimentos</div></footer>
