<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import OfferCard from '../components/OfferCard.svelte';
    import type { Offer } from '../types';
    let { product }: { product: Offer } = $props();
</script>

<Layout title={product.name_product}>
    <section class="stack reading">
        <Link href="/produtosdisponiveis">Voltar às ofertas</Link>
        <h1>{product.name_product}</h1>
        <OfferCard {product} details />
    </section>
</Layout>
