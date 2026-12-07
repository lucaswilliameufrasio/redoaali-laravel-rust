<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import { windowLabel } from '../format';
    import type { Offer } from '../types';
    let { product }: { product: Offer } = $props();
</script>

<article class="panel stack">
    <p class="metric">{product.amount}<span class="muted"> unidades</span></p>
    <p><strong>{product.business_name}</strong> · {product.name_place}</p>
    <p>{windowLabel(product.available_from, product.available_until)}</p>
    <p>{product.address}</p>
    <Form action="/carrinho" method="post">
        {#snippet children({ processing })}
            <input type="hidden" name="id" value={product.id} />
            <button type="submit" disabled={processing}>Adicionar ao carrinho</button>
        {/snippet}
    </Form>
</article>
