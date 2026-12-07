<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import { windowLabel } from '../format';
    import type { Pickup } from '../types';
    let { id, items, expired }: { id: number; items: (Pickup & { expired: boolean })[]; expired: boolean } = $props();
</script>

<Layout title={`Reserva #${id}`}>
    <section class="stack">
        <Link href="/minhasreservas">Minhas reservas</Link>
        <h1>Reserva #{id}</h1>
        <span class="tag" class:warn={expired}>{expired ? 'Janela encerrada' : 'Confirmada'}</span>
        <div class="cards">
            {#each items as item (item.id)}
                <article class="card stack">
                    <h2>{item.name_product} · {item.amount} un.</h2>
                    <p>{windowLabel(item.pickup_from, item.pickup_until)}{item.expired ? ' (encerrada)' : ''}</p>
                    <p>{item.name_place} · {item.address}</p>
                    {#if item.pickup_instructions}<p>{item.pickup_instructions}</p>{/if}
                </article>
            {/each}
        </div>
    </section>
</Layout>
