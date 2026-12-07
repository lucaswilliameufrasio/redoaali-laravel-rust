<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { windowLabel } from '../format';
    import type { Offer } from '../types';
    let { product, details = false }: { product: Offer; details?: boolean } = $props();
</script>

<article class="card stack">
    {#if !details}<h2>{product.name_product}</h2>{/if}
    <span class="tag">{product.amount} disponíveis</span>
    <p>{product.business_name} · {product.name_place}</p>
    <p>{windowLabel(product.available_from, product.available_until)}</p>
    {#if details}<p>{product.address}</p>{/if}
    <div class="row">
        {#if !details}<Link href={`/produtosdisponiveis/${product.id}`}>Ver detalhes</Link>{/if}
        <Form action="/carrinho" method="post">
            {#snippet children({ processing })}
                <input type="hidden" name="id" value={product.id} />
                <button type="submit" disabled={processing}>Adicionar ao carrinho</button>
            {/snippet}
        </Form>
    </div>
</article>
