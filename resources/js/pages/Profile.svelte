<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';

    let { business_name, representative_name, cnpj, email, contacts }: {
        business_name: string; representative_name: string; cnpj?: string; email: string;
        contacts: { tipo: string; numero: string }[];
    } = $props();
</script>

<Layout title="Perfil">
    <section class="stack reading">
        <h1>Seu perfil</h1>
        <p>{email}{#if cnpj} · CNPJ {cnpj}{/if}</p>
        <Form class="panel stack" action="/perfil" method="patch">
            {#snippet children({ processing })}
                <label>Organização <input name="business_name" defaultValue={business_name} maxlength="160" required /></label>
                <label>Representante <input name="representative_name" defaultValue={representative_name} maxlength="160" required /></label>
                {#if cnpj}
                    <label>Telefone fixo <input name="telefone" type="tel" defaultValue={contacts.find((phone) => phone.tipo === 'telefone')?.numero} /></label>
                    <label>Celular <input name="celular" type="tel" defaultValue={contacts.find((phone) => phone.tipo === 'celular')?.numero} /></label>
                {/if}
                <div><button type="submit" disabled={processing}>Salvar perfil</button></div>
            {/snippet}
        </Form>
    </section>
</Layout>
