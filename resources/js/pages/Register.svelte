<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';

    let role = $state('doador');
</script>

<Layout title="Cadastrar organização">
    <section class="stack reading">
        <h1>Cadastrar organização</h1>
        <p>Depois do cadastro, aguarde a aprovação da administração para acessar o sistema.</p>
        <Form class="panel stack" action="/cadastrar" method="post">
            {#snippet children({ processing })}
                <label>Tipo de conta
                    <select name="role" bind:value={role}>
                        <option value="doador">Doador</option>
                        <option value="beneficiario">Beneficiário</option>
                    </select>
                </label>
                <div class="fields">
                    <label>Organização <input name="business_name" autocomplete="organization" maxlength="160" required /></label>
                    <label>Representante <input name="representative_name" autocomplete="name" maxlength="160" required /></label>
                    <label>CNPJ <input name="cnpj" maxlength="18" required /></label>
                    <label>E-mail <input name="email" type="email" autocomplete="email" required /></label>
                    <label>Telefone fixo com DDD <input name="telefone" type="tel" autocomplete="tel" /></label>
                    <label>Celular com DDD <input name="celular" type="tel" /></label>
                    <label>Senha <input name="password" type="password" autocomplete="new-password" minlength="8" required /></label>
                    <label>Confirmar senha <input name="password_confirmation" type="password" autocomplete="new-password" minlength="8" required /></label>
                </div>
                {#if role === 'doador'}
                    <label>Primeiro endereço de retirada <input name="address" maxlength="240" required /></label>
                    <label>Tipo de local <input name="place_type" placeholder="Ex.: feira" maxlength="30" required /></label>
                {/if}
                <div><button type="submit" disabled={processing}>Enviar cadastro</button></div>
            {/snippet}
        </Form>
    </section>
</Layout>
