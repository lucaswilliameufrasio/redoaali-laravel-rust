<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Filter from '../components/Filter.svelte';
    import Pagination from '../components/Pagination.svelte';
    import { windowLabel } from '../format';
    import type { Listing, Offer } from '../types';

    let { listing, q }: { listing: Listing<Offer>; q: string } = $props();
</script>

<Layout title="Ofertas de alimentos">
    <section class="stack">
        <h1>Ofertas de alimentos</h1>
        <p>Confira o estoque e o horário de retirada antes de reservar.</p>
        <Filter path="/produtosdisponiveis" {q} label="Buscar alimento ou doador" />
        {#if listing.rows.length === 0}
            <p>Nenhuma oferta disponível para esta busca.</p>
        {/if}
        <div class="ledger">
            {#each listing.rows as product (product.id)}
                <article>
                    <div class="stack" style="gap: .25rem">
                        <h2>{product.name_product}</h2>
                        <p>{product.business_name} · {product.address}</p>
                        <p class="muted">{windowLabel(product.available_from, product.available_until)}</p>
                    </div>
                    <p class="qty">{product.amount}<span>unidades</span></p>
                    <div class="row">
                        <Link href={`/produtosdisponiveis/${product.id}`}>Ver detalhes</Link>
                        <Form action="/carrinho" method="post">
                            {#snippet children({ processing })}
                                <input type="hidden" name="id" value={product.id} />
                                <button type="submit" disabled={processing}>Adicionar ao carrinho</button>
                            {/snippet}
                        </Form>
                    </div>
                </article>
            {/each}
        </div>
        <Pagination path="/produtosdisponiveis" {q} next={listing.next} />
    </section>
</Layout>
