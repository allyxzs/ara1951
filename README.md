# ara1951 · Street Food Atlas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**A cart, an awning, twelve dishes — street food origins on one map.**

## What it does

A curated atlas of street foods from the Americas, Europe, Asia and Africa, each with city, base ingredient, spice level (0–5), vegetarian flag, price tier and a short origin note in English, Portuguese and Spanish. Filter by region, maximum spice, vegetarian-only or search, and sort by name, spice or price.

## Demo (deterministic, offline)

```bash
./bin/ara1951 demo
./bin/ara1951 atlas exemplo/filter.json
```

```json
{
  "region": "all",
  "max_spice": 5,
  "vegetarian_only": false,
  "count": 12,
  "vegetarian_count": 7,
  "avg_spice": 2.33,
  "by_region": [{"region":"americas","count":3}, {"region":"europe","count":3}, {"region":"asia","count":4}, {"region":"africa","count":2}],
  "items": [
{
      "name": "Acarajé",
      "city": "Salvador",
      "country": "Brazil",
      "region": "americas",
      "base": "legume",
      "spice": 4,
      "vegetarian": true,
      "price_tier": 1,
      "note_en": "Black-eyed pea fritter fried in dendê oil, sold by baianas in white dress.",
      "note_pt": "Bolinho de feijão-fradinho frito no azeite de dendê, vendido pelas baianas de branco.",
      "note_es": "Buñuelo de frijol carita frito en aceite de dendê, vendido por las baianas de blanco."
    },
{
      "name": "Arancini",
      "city": "Sicily",
      "country": "Italy",
      "region": "europe",
      "base": "rice",
      "spice": 0,
      "vegetarian": true,
      "price_tier": 1,
      "note_en": "Breaded fried rice balls, a Sicilian way to carry a full meal in one hand.",
      "note_pt": "Bolinhos de arroz empanados e fritos, jeito siciliano de levar uma refeição numa mão.",
      "note_es": "Bolas de arroz empanadas y fritas, forma siciliana de llevar una comida en una mano."
    },
{
      "name": "Bunny chow",
      "city": "Durban",
      "country": "South Africa",
      "region": "africa",
      "base": "wheat",
      "spice": 4,
      "vegetarian": true,
      "price_tier": 2,
      "note_en": "Curry served inside a hollowed loaf, created by Indian-South African cooks.",
      "note_pt": "Curry servido dentro de um pão escavado, criado por cozinheiros indianos sul-africanos.",
      "note_es": "Curry servido dentro de un pan ahuecado, creado por cocineros indios sudafricanos."
    },
{
      "name": "Bánh mì",
      "city": "Ho Chi Minh City",
      "country": "Vietnam",
      "region": "asia",
      "base": "wheat",
      "spice": 3,
      "vegetarian": false,
      "price_tier": 1,
      "note_en": "Crisp baguette with pâté, pickles and herbs — French bread, Vietnamese soul.",
      "note_pt": "Baguete crocante com patê, picles e ervas — pão francês, alma vietnamita.",
      "note_es": "Baguette crujiente con paté, encurtidos y hierbas: pan francés, alma vietnamita."
    },
{
      "name": "Churros",
      "city": "Madrid",
      "country": "Spain",
      "region": "europe",
      "base": "sweet",
      "spice": 0,
      "vegetarian": true,
      "price_tier": 1,
      "note_en": "Ridged fried dough rolled in sugar, eaten with thick hot chocolate.",
      "note_pt": "Massa frita estriada passada no açúcar, comida com chocolate quente espesso.",
      "note_es": "Masa frita estriada con azúcar, comida con chocolate caliente espeso."
    },
{
      "name": "Currywurst",
      "city": "Berlin",
      "country": "Germany",
      "region": "europe",
      "base": "meat",
      "spice": 2,
      "vegetarian": false,
      "price_tier": 1,
      "note_en": "Sliced sausage in curry ketchup, created in post-war Berlin in 1949.",
      "note_pt": "Linguiça fatiada com ketchup de curry, criada na Berlim do pós-guerra em 1949.",
      "note_es": "Salchicha en rodajas con kétchup de curry, creada en el Berlín de posguerra en 1949."
    },
{
      "name": "Pad thai",
      "city": "Bangkok",
      "country": "Thailand",
      "region": "asia",
      "base": "rice",
      "spice": 3,
      "vegetarian": true,
      "price_tier": 1,
      "note_en": "Rice noodles with tamarind and peanuts, promoted as a national dish in the 1930s.",
      "note_pt": "Macarrão de arroz com tamarindo e amendoim, promovido a prato nacional nos anos 1930.",
      "note_es": "Fideos de arroz con tamarindo y maní, promovido como plato nacional en los años 1930."
    },
{
      "name": "Poutine",
      "city": "Quebec",
      "country": "Canada",
      "region": "americas",
      "base": "potato",
      "spice": 0,
      "vegetarian": true,
      "price_tier": 2,
      "note_en": "Fries, cheese curds and gravy, born in rural Quebec in the late 1950s.",
      "note_pt": "Batata frita, queijo coalho em grãos e molho, nascido no interior do Quebec no fim dos anos 1950.",
      "note_es": "Papas fritas, cuajada de queso y salsa, nacido en el Quebec rural a fines de los años 1950."
    },
{
      "name": "Samosa",
      "city": "Delhi",
      "country": "India",
      "region": "asia",
      "base": "wheat",
      "spice": 3,
      "vegetarian": true,
      "price_tier": 1,
      "note_en": "Crisp pastry with spiced potato, traveled the Silk Road into South Asia.",
      "note_pt": "Pastel crocante de batata temperada, viajou pela Rota da Seda até o sul da Ásia.",
      "note_es": "Empanadilla crujiente de papa especiada, viajó por la Ruta de la Seda hasta el sur de Asia."
    },
{
      "name": "Suya",
      "city": "Lagos",
      "country": "Nigeria",
      "region": "africa",
      "base": "meat",
      "spice": 5,
      "vegetarian": false,
      "price_tier": 1,
      "note_en": "Skewered beef in peanut spice rub, grilled over open coals by mai suya.",
      "note_pt": "Espetinho de carne com tempero de amendoim, grelhado na brasa pelos mai suya.",
      "note_es": "Brocheta de res con especias de maní, a la brasa por los mai suya."
    },
{
      "name": "Tacos al pastor",
      "city": "Mexico City",
      "country": "Mexico",
      "region": "americas",
      "base": "corn",
      "spice": 3,
      "vegetarian": false,
      "price_tier": 1,
      "note_en": "Marinated pork shaved from a vertical spit, a Lebanese-Mexican creation.",
      "note_pt": "Porco marinado fatiado do espeto vertical, criação libanesa-mexicana.",
      "note_es": "Cerdo marinado cortado del trompo vertical, creación libanesa-mexicana."
    },
{
      "name": "Takoyaki",
      "city": "Osaka",
      "country": "Japan",
      "region": "asia",
      "base": "seafood",
      "spice": 1,
      "vegetarian": false,
      "price_tier": 2,
      "note_en": "Batter balls with octopus, flipped with picks on a cast-iron plate since 1935.",
      "note_pt": "Bolinhos de massa com polvo, virados com palitos na chapa de ferro desde 1935.",
      "note_es": "Bolitas de masa con pulpo, giradas con palillos en plancha de hierro desde 1935."
    }
  ]
}
```

![Screenshot](assets/print.png)

Chart generated by the tool itself (`./bin/ara1951 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Run it

```bash
./bin/ara1951 serve        # http://127.0.0.1:19510
./bin/ara1951 --version
make check
```

Then open the printed address (127.0.0.1 only). The interface is trilingual: English by default, with PT/ES selector and saved preference.

## Local API

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1951","porta":19510}` |
| `GET /api/demo` | deterministic demo result |
| `POST /api/atlas` | main calculation, JSON body like `exemplo/filter.json` |

All endpoints are local JSON; nothing leaves your machine.

## Tests

```bash
make check
```

Tests cover the core calculations, validation, chart determinism, the trilingual page (same i18n keys in EN/PT/ES) and the three READMEs.

## Privacy

Local-first: binds only to 127.0.0.1, zero dependencies, no CDN, no telemetry, no external network.

## Honest limits

Origin notes are short cultural summaries, not exhaustive food history — several dishes have contested origins and many local variants. Spice and price tiers are rough planning guides, not measurements; always ask vendors about ingredients if you have allergies, since recipes vary by stall.

## License

MIT © 2026 allyxzs. Part of the ARA family (19xx — Food, Flavor & Origins).
