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
        <Link class="brand" href="/">
            <span class="seal" aria-hidden="true">
                <svg viewBox="0 0 32 32" width="19" height="19"><path d="M5 13h22l-3.2 14H8.2z" fill="#123c2c" /><path d="M12 13c0-7 3.4-9.4 9.6-9.4C20.6 9.8 18 13 12 13z" fill="#123c2c" /></svg>
            </span>RedoaAli
        </Link>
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
<footer><div class="wrap">RedoaAli · rede de doação de alimentos em Santarém, Pará</div></footer>
