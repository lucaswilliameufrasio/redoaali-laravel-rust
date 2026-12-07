<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import type { Address } from '../types';
    let { address }: { address?: Address } = $props();
</script>

<Form class="panel stack reading" action={address ? `/enderecos/${address.id}` : '/enderecos'} method={address ? 'patch' : 'post'}>
    {#snippet children({ processing })}
        <label>Nome do local <input name="name_place" defaultValue={address?.name_place} maxlength="60" required /></label>
        <label>Endereço <input name="address" defaultValue={address?.address} maxlength="240" required /></label>
        <label>Tipo de local <input name="type" defaultValue={address?.type} maxlength="30" required /></label>
        <div class="fields">
            <label>Latitude (opcional) <input name="lat" type="number" step="any" min="-90" max="90" defaultValue={address?.lat} /></label>
            <label>Longitude (opcional) <input name="lng" type="number" step="any" min="-180" max="180" defaultValue={address?.lng} /></label>
        </div>
        <div><button type="submit" disabled={processing}>Salvar endereço</button></div>
    {/snippet}
</Form>
