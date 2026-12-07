<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Pagination from '../components/Pagination.svelte';
    import Filter from '../components/Filter.svelte';
    import type { Listing } from '../types';
    type Account = {
        id: number; business_name: string; representative_name: string;
        email: string; cnpj: string; role: string; status: boolean;
    };
    let { listing, q }: { listing: Listing<Account>; q: string } = $props();
    const path = '/admin/listausuarios';
    const statusData = (account: Account) => () => ({ status: !account.status });
</script>

<Layout title="Usuários cadastrados">
    <section class="stack">
        <Link href="/admin">Administração</Link>
        <h1>Usuários cadastrados</h1>
        <Filter {path} {q} label="Buscar organização, e-mail ou CNPJ" />
        {#if listing.rows.length === 0}<p>Nenhuma conta encontrada.</p>{/if}
        <div class="cards">
            {#each listing.rows as account (account.id)}
                <article class="card stack">
                    <h2>{account.business_name}</h2>
                    <p>{account.role} · {account.representative_name}</p>
                    <p>{account.email} · CNPJ {account.cnpj}</p>
                    <span class="tag" class:warn={!account.status}>{account.status ? 'Ativa' : 'Inativa'}</span>
                    <Form action={`${path}/${account.id}`} method="patch" transform={statusData(account)}>
                        {#snippet children({ processing })}
                            <button type="submit" class:danger={account.status} disabled={processing}>
                                {account.status ? 'Desativar conta' : 'Ativar conta'}
                            </button>
                        {/snippet}
                    </Form>
                </article>
            {/each}
        </div>
        <Pagination {path} {q} next={listing.next} />
    </section>
</Layout>
