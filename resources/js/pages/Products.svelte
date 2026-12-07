<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Filter from '../components/Filter.svelte';
    import Pagination from '../components/Pagination.svelte';
    import { formatDate } from '../format';
    import type { Listing, Product } from '../types';
    let { listing, q, admin }: { listing: Listing<Product>; q: string; admin: boolean } = $props();
    const path = $derived(admin ? '/admin/listaprodutos' : '/produtos');
</script>

<Layout title={admin ? 'Produtos cadastrados' : 'Meus produtos'}>
    <section class="stack">
        <h1>{admin ? 'Produtos cadastrados' : 'Meus produtos'}</h1>
        {#if !admin}
            <div class="row">
                <Link class="button" href="/cadastrarprodutos">Cadastrar produto</Link>
                <Link href="/quemreservou">Ver quem reservou</Link>
            </div>
        {/if}
        <Filter {path} {q} label="Buscar produto" />
        {#if listing.rows.length === 0}
            <p>Nenhum produto encontrado.</p>
        {/if}
        <div class="cards">
            {#each listing.rows as product (product.id)}
                <article class="card stack">
                    <h2>{product.name_product}</h2>
                    <span class="tag">{product.amount} em estoque</span>
                    <p>{product.name_place} · {product.address}</p>
                    <p>{formatDate(product.datadisponivel)} · {product.horarioinicial.slice(0, 5)}–{product.horariofinal.slice(0, 5)}</p>
                    <div class="row">
                        <Link href={`${path}/${product.id}`}>Editar produto</Link>
                        <Form action={`${path}/${product.id}`} method="delete">
                            <button class="danger" type="submit">Excluir produto</button>
                        </Form>
                    </div>
                </article>
            {/each}
        </div>
        <Pagination {path} {q} next={listing.next} />
    </section>
</Layout>
