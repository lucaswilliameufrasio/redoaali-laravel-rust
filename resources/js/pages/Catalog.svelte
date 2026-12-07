<script lang="ts">
    import Layout from '../components/Layout.svelte';
    import Filter from '../components/Filter.svelte';
    import OfferCard from '../components/OfferCard.svelte';
    import Pagination from '../components/Pagination.svelte';
    import type { Listing, Offer } from '../types';

    let { listing, q }: { listing: Listing<Offer>; q: string } = $props();
</script>

<Layout title="Ofertas de alimentos">
    <section class="stack">
        <h1>Ofertas de alimentos</h1>
        <p>Confira o estoque e o horário de retirada antes de reservar.</p>
        <Filter path="/produtosdisponiveis" {q} label="Buscar alimento ou doador" />
        {#if listing.rows.length === 0}<p>Nenhuma oferta disponível para esta busca.</p>{/if}
        <div class="cards">
            {#each listing.rows as product (product.id)}<OfferCard {product} />{/each}
        </div>
        <Pagination path="/produtosdisponiveis" {q} next={listing.next} />
    </section>
</Layout>
