# Design system — RedoaAli

Direção: **banca de feira**. O produto é uma rede de doação de alimentos em
Santarém, Pará; a interface deve lembrar uma banca real — etiqueta de preço,
papel kraft, cartaz condensado e foto de feira — sem virar tema decorativo.

## Referência

- `public/img/feira.jpg`: fotografia da banca que já existia no repositório
  original do RedoaAli (`public/img/homeimage.jpg`, commit `402e395`). Ela
  governa o hero: produto real, etiquetas manuscritas e saturação de feira.
- Etiqueta de preço manuscrita: vira o selo "R$ 0,00 / doação do dia" sobre a
  foto. É o único elemento manuscrito da interface.

## Tokens

| Token | Valor | Uso |
| --- | --- | --- |
| `--folha` | `#123c2c` | Header, rodapé, botão primário, sombra sólida |
| `--tomate` | `#b83a2b` | Quantidade, números de destaque, ação destrutiva |
| `--pimentao` | `#e9a21f` | Faixa do header, selo da marca, foco em fundo escuro |
| `--kraft` | `#e6d5b8` | Hero, avisos |
| `--papel` | `#fdfaf2` | Fundo geral e superfícies |
| `--tinta` | `#17261f` | Texto e bordas |
| `--linha` | `#c6b38f` | Réguas de lista |

Tipografia: `Barlow Condensed` para títulos e ações; `Barlow` para texto;
`Caveat` só na etiqueta de doação. Fallbacks locais evitam tela em branco se a
fonte não carregar.

## Regras

- Superfícies têm borda de 2px na tinta, sem cantos arredondados e com sombra
  sólida deslocada — não há sombra difusa.
- Listas densas (`.ledger`) para catálogo e itens a expirar; cards (`.card`) só
  para painéis com poucos itens.
- Títulos em caixa alta apenas em `h1` e nos botões.
- A foto é conteúdo, não decoração; não há ilustração vetorial no hero.
- Foco visível em todos os controles; contraste mínimo de 4.5:1 no texto.

## Onde está

`resources/css/app.css` concentra tokens e componentes. As páginas Svelte usam
essas classes; qualquer tela nova deve reutilizá-las antes de criar estilo
local.

## Capturas

![Início](screenshots/home.png)

![Catálogo de ofertas](screenshots/catalogo.png)

![Administração](screenshots/admin.png)

![Início no celular](screenshots/home-mobile.png)
