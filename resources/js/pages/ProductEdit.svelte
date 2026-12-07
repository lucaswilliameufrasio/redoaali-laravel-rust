<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import type { Place, Product } from '../types';
    let { product, places, admin = false }: { product?: Product; places: Place[]; admin?: boolean } = $props();
    const base = $derived(admin ? '/admin/listaprodutos' : '/produtos');
    const title = $derived(product ? 'Editar produto' : 'Cadastrar produto');
</script>

<Layout {title}>
    <section class="stack reading">
        <Link href={base}>Voltar aos produtos</Link>
        <h1>{title}</h1>
        {#if places.length === 0}
            <p>Antes de cadastrar um produto, <Link href="/enderecos">adicione um endereço de retirada</Link>.</p>
        {:else}
            <Form class="panel stack" action={product ? `${base}/${product.id}` : '/cadastrarprodutos'} method={product ? 'patch' : 'post'}>
                {#snippet children({ processing })}
                    <label>Nome do produto <input name="name_product" defaultValue={product?.name_product} maxlength="160" required /></label>
                    <label>Quantidade <input name="amount" type="number" min="0" max="2147483647" defaultValue={product?.amount} required /></label>
                    <label>Local de retirada
                        <select name="id_local" required>
                            {#each places as place (place.id)}
                                <option value={place.id} selected={place.id === product?.id_local}>{place.name_place} · {place.address}</option>
                            {/each}
                        </select>
                    </label>
                    <label>Data de retirada <input name="datadisponivel" type="date" defaultValue={product?.datadisponivel} required /></label>
                    <div class="fields">
                        <label>Horário inicial <input name="horarioinicial" type="time" defaultValue={product?.horarioinicial.slice(0, 5)} required /></label>
                        <label>Horário final <input name="horariofinal" type="time" defaultValue={product?.horariofinal.slice(0, 5)} required /></label>
                    </div>
                    <p class="muted">Horário de Santarém (PA).</p>
                    <label>Instruções de retirada <textarea name="pickup_instructions" defaultValue={product?.pickup_instructions} maxlength="500"></textarea></label>
                    <div><button type="submit" disabled={processing}>Salvar produto</button></div>
                {/snippet}
            </Form>
        {/if}
    </section>
</Layout>
