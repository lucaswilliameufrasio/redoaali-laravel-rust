<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import Filter from '../components/Filter.svelte';
    import Pagination from '../components/Pagination.svelte';
    import AddressForm from '../components/AddressForm.svelte';
    import type { Address, Listing } from '../types';
    let { listing, q }: { listing: Listing<Address>; q: string } = $props();
</script>

<Layout title="Endereços">
    <div class="stack">
        <h1>Endereços de retirada</h1>
        <Filter path="/enderecos" {q} label="Buscar local ou endereço" />
        {#if listing.rows.length === 0}
            <p>Nenhum endereço encontrado.</p>
        {/if}
        <div class="cards">
            {#each listing.rows as place (place.id)}
                <article class="card stack">
                    <h2>{place.name_place}</h2>
                    <p>{place.address} · {place.type}</p>
                    <div class="row">
                        <Link href={`/enderecos/${place.id}`}>Editar endereço</Link>
                        <Form action={`/enderecos/${place.id}`} method="delete">
                            <button class="danger" type="submit">Excluir endereço</button>
                        </Form>
                    </div>
                </article>
            {/each}
        </div>
        <Pagination path="/enderecos" next={listing.next} {q} />
        <h2 class="section">Adicionar endereço</h2>
        <AddressForm />
    </div>
</Layout>
