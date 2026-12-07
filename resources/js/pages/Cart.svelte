<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';

    type Item = { id: number; name_product: string; amount: number; stock: number };
    let { items, request_key }: { items: Item[]; request_key: string } = $props();
    const ready = $derived(items.length > 0 && items.every((item) => item.stock >= item.amount));
</script>

<Layout title="Carrinho">
    <section class="stack">
        <h1>Carrinho</h1>
        <Link href="/produtosdisponiveis">Voltar às ofertas</Link>
        {#if items.length === 0}
            <p>Seu carrinho está vazio.</p>
        {:else}
            <div class="cards">
                {#each items as item (item.id)}
                    <article class="card stack">
                        <h2>{item.name_product}</h2>
                        <p>{item.amount} no carrinho · {item.stock} disponíveis</p>
                        {#if item.stock > 0}
                            <Form class="row" action={`/carrinho/${item.id}`} method="patch">
                                {#snippet children({ processing })}
                                    <label>Quantidade <input name="amount" type="number" min="1" max={item.stock} defaultValue={item.amount} required /></label>
                                    <button class="secondary" type="submit" disabled={processing}>Atualizar quantidade</button>
                                {/snippet}
                            </Form>
                        {:else}
                            <p class="tag warn">Indisponível</p>
                        {/if}
                        <Form action={`/carrinho/${item.id}`} method="delete">
                            <button class="danger" type="submit">Remover item</button>
                        </Form>
                    </article>
                {/each}
            </div>
            {#if !ready}<p>Ajuste a quantidade ou remova os itens indisponíveis para reservar.</p>{/if}
            <div class="row">
                <Form action="/concluirreserva" method="post">
                    {#snippet children({ processing })}
                        <input name="request_key" type="hidden" value={request_key} />
                        <button type="submit" disabled={processing || !ready}>Confirmar reserva</button>
                    {/snippet}
                </Form>
                <Form action="/carrinho" method="delete">
                    <button class="danger" type="submit">Esvaziar carrinho</button>
                </Form>
            </div>
        {/if}
    </section>
</Layout>
