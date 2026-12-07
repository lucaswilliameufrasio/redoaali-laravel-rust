<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    import AddressForm from '../components/AddressForm.svelte';
    import type { Address } from '../types';
    let { address }: { address: Address } = $props();
</script>

<Layout title="Editar endereço">
    <section class="stack">
        <Link href="/enderecos">Endereços de retirada</Link>
        <h1>Editar endereço</h1>
        <AddressForm {address} />
    </section>
</Layout>
