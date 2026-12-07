<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Pagination from '../components/Pagination.svelte';
    import { windowLabel } from '../format';
    import type { Listing } from '../types';
    type Reservation = {
        id: number; total_items: number; pickup_from: string; pickup_until: string; expired: boolean;
    };
    let { listing }: { listing: Listing<Reservation> } = $props();
</script>

<Layout title="Minhas reservas">
    <section class="stack">
        <h1>Minhas reservas</h1>
        {#if listing.rows.length === 0}
            <p>Você ainda não tem reservas. <Link href="/produtosdisponiveis">Ver ofertas</Link></p>
        {/if}
        <div class="cards">
            {#each listing.rows as reservation (reservation.id)}
                <article class="card stack">
                    <h2>Reserva #{reservation.id}</h2>
                    <span class="tag" class:warn={reservation.expired}>{reservation.expired ? 'Janela encerrada' : 'Confirmada'}</span>
                    <p>{reservation.total_items} un. · {windowLabel(reservation.pickup_from, reservation.pickup_until)}</p>
                    <Link href={`/minhasreservas/${reservation.id}`}>Consultar retirada</Link>
                </article>
            {/each}
        </div>
        <Pagination path="/minhasreservas" next={listing.next} />
    </section>
</Layout>
