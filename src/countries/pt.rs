//! Portugal: mandatory public holidays (Código do Trabalho, article 234). Corpus Christi,
//! 5 October, 1 November and 1 December were suspended from 2013 to 2015. Carnival is optional and
//! listed as an observance.

use super::prelude::*;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Ano Novo", Fixed(1, 1)),
    Rule::new("carnival", "Carnival", "Carnaval", Easter(-47)).observance(),
    Rule::new("good_friday", "Good Friday", "Sexta-feira Santa", Easter(-2)),
    Rule::new("easter_sunday", "Easter Sunday", "Domingo de Páscoa", Easter(0)),
    Rule::new("freedom_day", "Freedom Day", "Dia da Liberdade", Fixed(4, 25)),
    Rule::new("labour_day", "Labour Day", "Dia do Trabalhador", Fixed(5, 1)),
    Rule::new("corpus_christi", "Corpus Christi", "Corpo de Deus", Easter(60)).until(2012),
    Rule::new("corpus_christi", "Corpus Christi", "Corpo de Deus", Easter(60)).since(2016),
    Rule::new(
        "portugal_day",
        "Portugal Day",
        "Dia de Portugal, de Camões e das Comunidades Portuguesas",
        Fixed(6, 10),
    ),
    Rule::new(
        "assumption_day",
        "Assumption Day",
        "Assunção de Nossa Senhora",
        Fixed(8, 15),
    ),
    Rule::new("republic_day", "Republic Day", "Implantação da República", Fixed(10, 5)).until(2012),
    Rule::new("republic_day", "Republic Day", "Implantação da República", Fixed(10, 5)).since(2016),
    Rule::new(
        "all_saints_day",
        "All Saints' Day",
        "Dia de Todos-os-Santos",
        Fixed(11, 1),
    )
    .until(2012),
    Rule::new(
        "all_saints_day",
        "All Saints' Day",
        "Dia de Todos-os-Santos",
        Fixed(11, 1),
    )
    .since(2016),
    Rule::new(
        "restoration_of_independence",
        "Restoration of Independence",
        "Restauração da Independência",
        Fixed(12, 1),
    )
    .until(2012),
    Rule::new(
        "restoration_of_independence",
        "Restoration of Independence",
        "Restauração da Independência",
        Fixed(12, 1),
    )
    .since(2016),
    Rule::new(
        "immaculate_conception",
        "Immaculate Conception",
        "Imaculada Conceição",
        Fixed(12, 8),
    ),
    Rule::new("christmas_day", "Christmas Day", "Natal", Fixed(12, 25)),
];

pub(crate) static DEFINITION: Definition = national("PT", "Portugal", "Portugal", "pt", RULES);
