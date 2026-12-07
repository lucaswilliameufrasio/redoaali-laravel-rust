<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
</script>

<Layout title="Entrar">
    <section class="reading stack">
        <h1>Entrar</h1>
        <Form class="panel stack" action="/login" method="post">
            {#snippet children({ processing })}
                <label>E-mail <input name="email" type="email" autocomplete="username" required /></label>
                <label>Senha <input name="password" type="password" autocomplete="current-password" required /></label>
                <div class="row"><button type="submit" disabled={processing}>Entrar</button> <Link href="/cadastrar">Criar conta</Link></div>
            {/snippet}
        </Form>
    </section>
</Layout>
