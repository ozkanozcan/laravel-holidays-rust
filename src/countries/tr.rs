//! Türkiye: Law No. 2429 on National Holidays and General Days Off (as amended by Law No. 6752),
//! with Ramazan Bayramı and Kurban Bayramı from the Diyanet table.
//!
//! The afternoons of 28 October and of each feast's eve (*arife*) are official half days.

use crate::islamic::IslamicFeast::{EidAlAdha, EidAlFitr};
use crate::islamic::{DIYANET, FeastTable};

use super::prelude::*;

const T: &FeastTable = &DIYANET;

const RULES: &[Rule] = &[
    Rule::new("new_years_day", "New Year's Day", "Yılbaşı", Fixed(1, 1)),
    Rule::new(
        "ramazan_bayrami_arife",
        "Eve of Ramadan Feast",
        "Ramazan Bayramı Arifesi",
        Islamic(T, EidAlFitr, -1),
    )
    .half_day(),
    Rule::new(
        "ramazan_bayrami_1",
        "Ramadan Feast Day 1",
        "Ramazan Bayramı 1. Gün",
        Islamic(T, EidAlFitr, 0),
    ),
    Rule::new(
        "ramazan_bayrami_2",
        "Ramadan Feast Day 2",
        "Ramazan Bayramı 2. Gün",
        Islamic(T, EidAlFitr, 1),
    ),
    Rule::new(
        "ramazan_bayrami_3",
        "Ramadan Feast Day 3",
        "Ramazan Bayramı 3. Gün",
        Islamic(T, EidAlFitr, 2),
    ),
    Rule::new(
        "national_sovereignty_and_childrens_day",
        "National Sovereignty and Children's Day",
        "Ulusal Egemenlik ve Çocuk Bayramı",
        Fixed(4, 23),
    ),
    Rule::new(
        "labour_day",
        "Labour and Solidarity Day",
        "Emek ve Dayanışma Günü",
        Fixed(5, 1),
    ),
    Rule::new(
        "youth_and_sports_day",
        "Commemoration of Atatürk, Youth and Sports Day",
        "Atatürk'ü Anma, Gençlik ve Spor Bayramı",
        Fixed(5, 19),
    ),
    Rule::new(
        "kurban_bayrami_arife",
        "Eve of Sacrifice Feast",
        "Kurban Bayramı Arifesi",
        Islamic(T, EidAlAdha, -1),
    )
    .half_day(),
    Rule::new(
        "kurban_bayrami_1",
        "Sacrifice Feast Day 1",
        "Kurban Bayramı 1. Gün",
        Islamic(T, EidAlAdha, 0),
    ),
    Rule::new(
        "kurban_bayrami_2",
        "Sacrifice Feast Day 2",
        "Kurban Bayramı 2. Gün",
        Islamic(T, EidAlAdha, 1),
    ),
    Rule::new(
        "kurban_bayrami_3",
        "Sacrifice Feast Day 3",
        "Kurban Bayramı 3. Gün",
        Islamic(T, EidAlAdha, 2),
    ),
    Rule::new(
        "kurban_bayrami_4",
        "Sacrifice Feast Day 4",
        "Kurban Bayramı 4. Gün",
        Islamic(T, EidAlAdha, 3),
    ),
    Rule::new(
        "democracy_and_national_unity_day",
        "Democracy and National Unity Day",
        "Demokrasi ve Millî Birlik Günü",
        Fixed(7, 15),
    )
    .since(2017),
    Rule::new("victory_day", "Victory Day", "Zafer Bayramı", Fixed(8, 30)),
    Rule::new(
        "republic_day_eve",
        "Republic Day Eve",
        "Cumhuriyet Bayramı Arifesi",
        Fixed(10, 28),
    )
    .half_day(),
    Rule::new("republic_day", "Republic Day", "Cumhuriyet Bayramı", Fixed(10, 29)),
];

pub(crate) static DEFINITION: Definition = Definition {
    years: 2020..=2035,
    ..national("TR", "Türkiye", "Türkiye", "tr", RULES)
};
