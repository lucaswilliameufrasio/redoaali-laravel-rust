<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import { untilLabel } from '../format';
    type Expiring = {
        id: number; name_product: string; amount: number; available_until: string; business_name: string;
    };
    type Health = {
        outbox_pending: number; outbox_oldest_seconds: number;
        notifications_failed_24h: number; dead_letters_24h: number;
    };
    let { overview, health }: {
        overview: {
            donors: number; beneficiaries: number; near_expiry: number; reservations: number;
            expiring: Expiring[];
        };
        health: Health;
    } = $props();
    const oldestMinutes = $derived(Math.floor(health.outbox_oldest_seconds / 60));
</script>

<Layout title="Administração">
    <section class="stack">
        <h1>Administração</h1>
        <div class="row">
            <Link class="button" href="/admin/listausuarios">Gerenciar usuários</Link>
            <Link class="button secondary" href="/admin/listaprodutos">Gerenciar produtos</Link>
            <a class="button secondary" href="/admin/reservas/exportar" download>Exportar reservas</a>
        </div>
        <div class="tally">
            <article><h2>Doadores ativos</h2><p class="metric">{overview.donors}</p></article>
            <article><h2>Beneficiários ativos</h2><p class="metric">{overview.beneficiaries}</p></article>
            <article><h2>Produtos a expirar</h2><p class="metric">{overview.near_expiry}</p><p>Nas próximas 48 horas</p></article>
            <article><h2>Reservas</h2><p class="metric">{overview.reservations}</p><p>Nos últimos 7 dias</p></article>
        </div>
        <div class="stack">
            <h2>Entrega de avisos</h2>
            <div class="tally trio">
                <article><h2>Eventos na fila</h2><p class="metric">{health.outbox_pending}</p><p>{health.outbox_pending === 0 ? 'Outbox em dia' : `Mais antigo há ${oldestMinutes} min`}</p></article>
                <article><h2>Avisos recusados</h2><p class="metric">{health.notifications_failed_24h}</p><p>Nas últimas 24 horas</p></article>
                <article><h2>Jobs esgotados</h2><p class="metric">{health.dead_letters_24h}</p><p>Dead letters nas últimas 24 horas</p></article>
            </div>
        </div>
        <div class="admin-expiring">
            <h2>Saem da janela nas próximas 48 horas</h2>
            {#if overview.expiring.length === 0}
                <p>Nenhum produto perto do fim da janela.</p>
            {:else}
                <div class="ledger">
                    {#each overview.expiring as product (product.id)}
                        <article>
                            <div class="stack" style="gap: .15rem">
                                <h3>{product.name_product}</h3>
                                <p class="muted">{product.business_name} · {product.amount} un.</p>
                            </div>
                            <p class="muted">{untilLabel(product.available_until)}</p>
                            <div class="row"><Link href={`/admin/listaprodutos/${product.id}`}>Editar produto</Link></div>
                        </article>
                    {/each}
                </div>
            {/if}
        </div>
    </section>
</Layout>
