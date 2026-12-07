<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Layout from '../components/Layout.svelte';
</script>

<Layout title="Rede de doação de alimentos">
    <section class="hero">
        <div class="hero-copy">
            <h1>O que sobra na banca vira janta na mesa.</h1>
            <p>Mercados, atacados e feiras de Santarém publicam o que podem doar. Instituições reservam e retiram no horário combinado.</p>
            <div class="row">
                <Link class="button" href="/cadastrar">Cadastrar organização</Link>
                <Link href="/login">Já tenho conta</Link>
            </div>
        </div>
        <div class="hero-photo">
            <img src="/img/feira.jpg" width="1620" height="1080" alt="Banca de feira com frutas, verduras e etiquetas de preço escritas à mão" fetchpriority="high" />
            <p class="ticket"><b>R$ 0,00</b>doação do dia</p>
        </div>
    </section>

    <section class="steps-block">
        <h2>Como a doação anda</h2>
        <ol class="steps">
            <li>
                <span class="n" aria-hidden="true">1</span>
                <div>
                    <h3>A organização se cadastra</h3>
                    <p>Doador ou beneficiário. A administração confere e libera o acesso.</p>
                </div>
            </li>
            <li>
                <span class="n" aria-hidden="true">2</span>
                <div>
                    <h3>O doador publica a banca</h3>
                    <p>Alimento, quantidade, local de retirada e a janela de horário.</p>
                </div>
            </li>
            <li>
                <span class="n" aria-hidden="true">3</span>
                <div>
                    <h3>A instituição reserva</h3>
                    <p>Escolhe o que consegue receber e confirma a reserva.</p>
                </div>
            </li>
            <li>
                <span class="n" aria-hidden="true">4</span>
                <div>
                    <h3>A retirada acontece</h3>
                    <p>Endereço, horário e contato ficam registrados para as duas partes.</p>
                </div>
            </li>
        </ol>
    </section>
</Layout>
