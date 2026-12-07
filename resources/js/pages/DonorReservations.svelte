<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Pagination from '../components/Pagination.svelte';
    import { windowLabel } from '../format';
    import type { Listing, Pickup } from '../types';
    type Reserved = Pickup & {
        reserva_id: number; business_name: string; representative_name: string;
        email: string; telefone?: string; celular?: string;
    };
    let { listing, reservation }: { listing: Listing<Reserved>; reservation?: number } = $props();
    const title = $derived(reservation ? `Reserva #${reservation}` : 'Quem reservou');
</script>

<Layout {title}>
    <section class="stack">
        {#if reservation}<Link href="/quemreservou">Ver todos os itens reservados</Link>{/if}
        <h1>{title}</h1>
        {#if !reservation}
            <div class="row">
                <a class="button secondary" href="/quemreservou/exportar" download>Exportar CSV</a>
            </div>
        {/if}
        {#if listing.rows.length === 0}
            <p>Nenhum item dos seus produtos foi reservado ainda.</p>
        {/if}
        <div class="cards">
            {#each listing.rows as item (item.id)}
                <article class="card stack">
                    <h2>{item.name_product} · {item.amount} un.</h2>
                    {#if !reservation}<Link href={`/quemreservou/${item.reserva_id}`}>Reserva #{item.reserva_id}</Link>{/if}
                    <p><strong>{item.business_name}</strong> · {item.representative_name}</p>
                    <p><a href={`mailto:${item.email}`}>{item.email}</a>
                        {#if item.telefone} · <a href={`tel:+55${item.telefone}`}>{item.telefone}</a>{/if}
                        {#if item.celular} · <a href={`tel:+55${item.celular}`}>{item.celular}</a>{/if}
                    </p>
                    <p>{windowLabel(item.pickup_from, item.pickup_until)} · {item.name_place}</p>
                    <p>{item.address}</p>
                    {#if item.pickup_instructions}<p>{item.pickup_instructions}</p>{/if}
                </article>
            {/each}
        </div>
        <Pagination path={reservation ? `/quemreservou/${reservation}` : '/quemreservou'} next={listing.next} />
    </section>
</Layout>
