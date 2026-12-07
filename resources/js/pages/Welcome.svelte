<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
</script>

<Layout title="Rede de doação de alimentos">
    <section class="hero">
        <div class="stack">
            <h1>Alimento bom tem destino.</h1>
            <p>Mercados, atacados e feiras encontram instituições que podem receber e distribuir suas doações.</p>
            <div class="row">
                <Link class="button" href="/cadastrar">Cadastrar organização</Link>
                <Link href="/login">Já tenho conta</Link>
            </div>
        </div>
        <div class="harvest stack">
            <svg viewBox="0 0 300 238" aria-hidden="true">
                <path d="M48 116h206l-29 92H78z" fill="#16392f"/>
                <path d="M63 139h178m-166 31h154" stroke="#ffd778" stroke-width="5"/>
                <path d="M146 117c-22-43-6-86 59-96-1 56-23 89-59 96Z" fill="#347153"/>
                <path d="M142 118c-39-2-65-28-69-67 47-1 73 23 69 67Z" fill="#bade99" stroke="#16392f" stroke-width="3"/>
                <path d="M145 118c7-32 31-57 48-80" fill="none" stroke="#16392f" stroke-width="4"/>
                <circle cx="223" cy="91" r="26" fill="#a63d2e"/>
                <circle cx="76" cy="100" r="18" fill="#f9a54d" stroke="#16392f" stroke-width="3"/>
            </svg>
        </div>
    </section>
</Layout>
