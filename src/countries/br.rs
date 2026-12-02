//! Brazil: national holidays (Laws 662/1949, 6.802/1980, 9.093/1995 and 14.759/2023). Carnival
//! and Corpus Christi are optional days for the federal government ("ponto facultativo") but
//! banks close, so they are bank days.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new(
        "new_years_day",
        "New Year's Day",
        "Confraternização Universal",
        Fixed(1, 1),
    ),
    Rule::new(
        "carnival_monday",
        "Carnival Monday",
        "Segunda-feira de Carnaval",
        Easter(-48),
    )
    .bank(),
    Rule::new(
        "carnival_tuesday",
        "Carnival Tuesday",
        "Terça-feira de Carnaval",
        Easter(-47),
    )
    .bank(),
    Rule::new("good_friday", "Good Friday", "Sexta-feira Santa", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Domingo de Páscoa", Easter(0)),
    Rule::new("tiradentes_day", "Tiradentes' Day", "Tiradentes", Fixed(4, 21)),
    Rule::new("labour_day", "Labour Day", "Dia do Trabalhador", Fixed(5, 1)),
    Rule::new("corpus_christi", "Corpus Christi", "Corpus Christi", Easter(60)).bank(),
    Rule::new(
        "independence_day",
        "Independence Day",
        "Independência do Brasil",
        Fixed(9, 7),
    ),
    Rule::new(
        "our_lady_of_aparecida",
        "Our Lady of Aparecida",
        "Nossa Senhora Aparecida",
        Fixed(10, 12),
    ),
    Rule::new("all_souls_day", "All Souls' Day", "Finados", Fixed(11, 2)),
    Rule::new(
        "republic_day",
        "Republic Proclamation Day",
        "Proclamação da República",
        Fixed(11, 15),
    ),
    Rule::new(
        "black_consciousness_day",
        "National Day of Zumbi and Black Consciousness",
        "Dia Nacional de Zumbi e da Consciência Negra",
        Fixed(11, 20),
    )
    .since(2024),
    Rule::new("christmas_day", "Christmas Day", "Natal", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("BR", "Brazil", "Brasil", "pt", RULES);
