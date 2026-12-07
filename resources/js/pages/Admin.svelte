<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
    let { overview }: {
        overview: { donors: number; beneficiaries: number; near_expiry: number; reservations: number };
    } = $props();
</script>

<Layout title="Administração">
    <section class="stack">
        <h1>Administração</h1>
        <div class="row">
            <Link class="button" href="/admin/listausuarios">Gerenciar usuários</Link>
            <Link class="button secondary" href="/admin/listaprodutos">Gerenciar produtos</Link>
        </div>
        <div class="cards">
            <article class="card"><h2>Doadores ativos</h2><p class="metric">{overview.donors}</p></article>
            <article class="card"><h2>Beneficiários ativos</h2><p class="metric">{overview.beneficiaries}</p></article>
            <article class="card"><h2>Produtos a expirar</h2><p class="metric">{overview.near_expiry}</p><p>Nas próximas 48 horas</p></article>
            <article class="card"><h2>Reservas</h2><p class="metric">{overview.reservations}</p><p>Nos últimos 7 dias</p></article>
        </div>
    </section>
</Layout>
