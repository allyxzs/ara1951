//! Street-food atlas core: curated dataset, filtering, sorting, stats.
//! Origin notes are short cultural summaries, not exhaustive history.

use crate::json::{escape, fmt_num, get_bool, get_number, get_string};

#[derive(Clone, Copy)]
pub struct Dish {
    pub name: &'static str,
    pub city: &'static str,
    pub country: &'static str,
    pub region: &'static str,
    pub base: &'static str,
    pub spice: u8,
    pub vegetarian: bool,
    pub price_tier: u8,
    pub note_en: &'static str,
    pub note_pt: &'static str,
    pub note_es: &'static str,
}

pub const DISHES: &[Dish] = &[
    Dish { name: "Acarajé", city: "Salvador", country: "Brazil", region: "americas", base: "legume", spice: 4, vegetarian: true, price_tier: 1, note_en: "Black-eyed pea fritter fried in dendê oil, sold by baianas in white dress.", note_pt: "Bolinho de feijão-fradinho frito no azeite de dendê, vendido pelas baianas de branco.", note_es: "Buñuelo de frijol carita frito en aceite de dendê, vendido por las baianas de blanco." },
    Dish { name: "Tacos al pastor", city: "Mexico City", country: "Mexico", region: "americas", base: "corn", spice: 3, vegetarian: false, price_tier: 1, note_en: "Marinated pork shaved from a vertical spit, a Lebanese-Mexican creation.", note_pt: "Porco marinado fatiado do espeto vertical, criação libanesa-mexicana.", note_es: "Cerdo marinado cortado del trompo vertical, creación libanesa-mexicana." },
    Dish { name: "Poutine", city: "Quebec", country: "Canada", region: "americas", base: "potato", spice: 0, vegetarian: true, price_tier: 2, note_en: "Fries, cheese curds and gravy, born in rural Quebec in the late 1950s.", note_pt: "Batata frita, queijo coalho em grãos e molho, nascido no interior do Quebec no fim dos anos 1950.", note_es: "Papas fritas, cuajada de queso y salsa, nacido en el Quebec rural a fines de los años 1950." },
    Dish { name: "Currywurst", city: "Berlin", country: "Germany", region: "europe", base: "meat", spice: 2, vegetarian: false, price_tier: 1, note_en: "Sliced sausage in curry ketchup, created in post-war Berlin in 1949.", note_pt: "Linguiça fatiada com ketchup de curry, criada na Berlim do pós-guerra em 1949.", note_es: "Salchicha en rodajas con kétchup de curry, creada en el Berlín de posguerra en 1949." },
    Dish { name: "Arancini", city: "Sicily", country: "Italy", region: "europe", base: "rice", spice: 0, vegetarian: true, price_tier: 1, note_en: "Breaded fried rice balls, a Sicilian way to carry a full meal in one hand.", note_pt: "Bolinhos de arroz empanados e fritos, jeito siciliano de levar uma refeição numa mão.", note_es: "Bolas de arroz empanadas y fritas, forma siciliana de llevar una comida en una mano." },
    Dish { name: "Bánh mì", city: "Ho Chi Minh City", country: "Vietnam", region: "asia", base: "wheat", spice: 3, vegetarian: false, price_tier: 1, note_en: "Crisp baguette with pâté, pickles and herbs — French bread, Vietnamese soul.", note_pt: "Baguete crocante com patê, picles e ervas — pão francês, alma vietnamita.", note_es: "Baguette crujiente con paté, encurtidos y hierbas: pan francés, alma vietnamita." },
    Dish { name: "Takoyaki", city: "Osaka", country: "Japan", region: "asia", base: "seafood", spice: 1, vegetarian: false, price_tier: 2, note_en: "Batter balls with octopus, flipped with picks on a cast-iron plate since 1935.", note_pt: "Bolinhos de massa com polvo, virados com palitos na chapa de ferro desde 1935.", note_es: "Bolitas de masa con pulpo, giradas con palillos en plancha de hierro desde 1935." },
    Dish { name: "Pad thai", city: "Bangkok", country: "Thailand", region: "asia", base: "rice", spice: 3, vegetarian: true, price_tier: 1, note_en: "Rice noodles with tamarind and peanuts, promoted as a national dish in the 1930s.", note_pt: "Macarrão de arroz com tamarindo e amendoim, promovido a prato nacional nos anos 1930.", note_es: "Fideos de arroz con tamarindo y maní, promovido como plato nacional en los años 1930." },
    Dish { name: "Samosa", city: "Delhi", country: "India", region: "asia", base: "wheat", spice: 3, vegetarian: true, price_tier: 1, note_en: "Crisp pastry with spiced potato, traveled the Silk Road into South Asia.", note_pt: "Pastel crocante de batata temperada, viajou pela Rota da Seda até o sul da Ásia.", note_es: "Empanadilla crujiente de papa especiada, viajó por la Ruta de la Seda hasta el sur de Asia." },
    Dish { name: "Bunny chow", city: "Durban", country: "South Africa", region: "africa", base: "wheat", spice: 4, vegetarian: true, price_tier: 2, note_en: "Curry served inside a hollowed loaf, created by Indian-South African cooks.", note_pt: "Curry servido dentro de um pão escavado, criado por cozinheiros indianos sul-africanos.", note_es: "Curry servido dentro de un pan ahuecado, creado por cocineros indios sudafricanos." },
    Dish { name: "Suya", city: "Lagos", country: "Nigeria", region: "africa", base: "meat", spice: 5, vegetarian: false, price_tier: 1, note_en: "Skewered beef in peanut spice rub, grilled over open coals by mai suya.", note_pt: "Espetinho de carne com tempero de amendoim, grelhado na brasa pelos mai suya.", note_es: "Brocheta de res con especias de maní, a la brasa por los mai suya." },
    Dish { name: "Churros", city: "Madrid", country: "Spain", region: "europe", base: "sweet", spice: 0, vegetarian: true, price_tier: 1, note_en: "Ridged fried dough rolled in sugar, eaten with thick hot chocolate.", note_pt: "Massa frita estriada passada no açúcar, comida com chocolate quente espesso.", note_es: "Masa frita estriada con azúcar, comida con chocolate caliente espeso." },
];

pub const REGIONS: &[&str] = &["americas", "europe", "asia", "africa"];

#[derive(Clone)]
pub struct Filter {
    pub region: String,
    pub max_spice: u8,
    pub vegetarian_only: bool,
    pub search: String,
    pub sort: String,
}

impl Default for Filter {
    fn default() -> Self {
        Filter { region: "all".into(), max_spice: 5, vegetarian_only: false,
                 search: String::new(), sort: "name".into() }
    }
}

pub fn parse_input(src: &str) -> Result<Filter, String> {
    let mut f = Filter::default();
    if let Some(r) = get_string(src, "region") {
        if r != "all" && !REGIONS.contains(&r.as_str()) {
            return Err("region must be all, americas, europe, asia or africa".into());
        }
        f.region = r;
    }
    if let Some(s) = get_number(src, "max_spice") {
        if !(0.0..=5.0).contains(&s) || s.fract() != 0.0 {
            return Err("max_spice must be an integer between 0 and 5".into());
        }
        f.max_spice = s as u8;
    }
    if let Some(v) = get_bool(src, "vegetarian_only") {
        f.vegetarian_only = v;
    }
    if let Some(q) = get_string(src, "search") {
        f.search = q;
    }
    if let Some(s) = get_string(src, "sort") {
        if !["name", "spice", "price"].contains(&s.as_str()) {
            return Err("sort must be name, spice or price".into());
        }
        f.sort = s;
    }
    Ok(f)
}

pub struct Atlas {
    pub filter: Filter,
    pub items: Vec<Dish>,
}

pub fn atlas(f: &Filter) -> Atlas {
    let q = f.search.to_lowercase();
    let mut items: Vec<Dish> = DISHES.iter().copied().filter(|d| {
        (f.region == "all" || d.region == f.region)
            && d.spice <= f.max_spice
            && (!f.vegetarian_only || d.vegetarian)
            && (q.is_empty()
                || d.name.to_lowercase().contains(&q)
                || d.city.to_lowercase().contains(&q)
                || d.country.to_lowercase().contains(&q))
    }).collect();
    match f.sort.as_str() {
        "spice" => items.sort_by(|a, b| b.spice.cmp(&a.spice).then(a.name.cmp(b.name))),
        "price" => items.sort_by(|a, b| a.price_tier.cmp(&b.price_tier).then(a.name.cmp(b.name))),
        _ => items.sort_by(|a, b| a.name.cmp(b.name)),
    }
    Atlas { filter: f.clone(), items }
}

pub fn demo() -> Atlas {
    atlas(&Filter::default())
}

pub fn region_counts() -> Vec<(&'static str, usize)> {
    REGIONS.iter().map(|r| (*r, DISHES.iter().filter(|d| d.region == *r).count())).collect()
}

fn dish_json(d: &Dish, ind: &str) -> String {
    format!(
        "{{\n{i}  \"name\": \"{}\",\n{i}  \"city\": \"{}\",\n{i}  \"country\": \"{}\",\n{i}  \"region\": \"{}\",\n{i}  \"base\": \"{}\",\n{i}  \"spice\": {},\n{i}  \"vegetarian\": {},\n{i}  \"price_tier\": {},\n{i}  \"note_en\": \"{}\",\n{i}  \"note_pt\": \"{}\",\n{i}  \"note_es\": \"{}\"\n{i}}}",
        escape(d.name), escape(d.city), escape(d.country), d.region, d.base,
        d.spice, d.vegetarian, d.price_tier,
        escape(d.note_en), escape(d.note_pt), escape(d.note_es), i = ind)
}

pub fn result_json(a: &Atlas) -> String {
    let veg = a.items.iter().filter(|d| d.vegetarian).count();
    let avg = if a.items.is_empty() { 0.0 } else {
        a.items.iter().map(|d| d.spice as f64).sum::<f64>() / a.items.len() as f64
    };
    let counts: Vec<String> = region_counts().iter()
        .map(|(r, c)| format!("{{\"region\":\"{}\",\"count\":{}}}", r, c)).collect();
    let items: Vec<String> = a.items.iter().map(|d| dish_json(d, "    ")).collect();
    format!(
        "{{\n  \"region\": \"{}\",\n  \"max_spice\": {},\n  \"vegetarian_only\": {},\n  \"count\": {},\n  \"vegetarian_count\": {},\n  \"avg_spice\": {},\n  \"by_region\": [{}],\n  \"items\": [\n{}\n  ]\n}}",
        a.filter.region, a.filter.max_spice, a.filter.vegetarian_only,
        a.items.len(), veg, fmt_num((avg * 100.0).round() / 100.0),
        counts.join(", "), items.join(",\n"))
}
