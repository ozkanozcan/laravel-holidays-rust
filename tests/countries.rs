//! The full holiday list of every country (and the regional calendars) for 2025 and 2026.
//!
//! Each expectation was checked against an independent reference; see `tests/README.md` for the
//! sources and for the intentional differences from them.

mod support;

use laravel_holidays::Country;
use support::assert_holidays;

#[test]
fn tr_2025() {
    assert_holidays(
        Country::Turkiye,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-03-29 Eve of Ramadan Feast [half day]
        2025-03-30 Ramadan Feast Day 1
        2025-03-31 Ramadan Feast Day 2
        2025-04-01 Ramadan Feast Day 3
        2025-04-23 National Sovereignty and Children's Day
        2025-05-01 Labour and Solidarity Day
        2025-05-19 Commemoration of Atatürk, Youth and Sports Day
        2025-06-05 Eve of Sacrifice Feast [half day]
        2025-06-06 Sacrifice Feast Day 1
        2025-06-07 Sacrifice Feast Day 2
        2025-06-08 Sacrifice Feast Day 3
        2025-06-09 Sacrifice Feast Day 4
        2025-07-15 Democracy and National Unity Day
        2025-08-30 Victory Day
        2025-10-28 Republic Day Eve [half day]
        2025-10-29 Republic Day
",
    );
}

#[test]
fn tr_2026() {
    assert_holidays(
        Country::Turkiye,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-03-19 Eve of Ramadan Feast [half day]
        2026-03-20 Ramadan Feast Day 1
        2026-03-21 Ramadan Feast Day 2
        2026-03-22 Ramadan Feast Day 3
        2026-04-23 National Sovereignty and Children's Day
        2026-05-01 Labour and Solidarity Day
        2026-05-19 Commemoration of Atatürk, Youth and Sports Day
        2026-05-26 Eve of Sacrifice Feast [half day]
        2026-05-27 Sacrifice Feast Day 1
        2026-05-28 Sacrifice Feast Day 2
        2026-05-29 Sacrifice Feast Day 3
        2026-05-30 Sacrifice Feast Day 4
        2026-07-15 Democracy and National Unity Day
        2026-08-30 Victory Day
        2026-10-28 Republic Day Eve [half day]
        2026-10-29 Republic Day
",
    );
}

#[test]
fn us_2025() {
    assert_holidays(
        Country::UnitedStates,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-20 Birthday of Martin Luther King, Jr.
        2025-02-17 Washington's Birthday
        2025-05-26 Memorial Day
        2025-06-19 Juneteenth National Independence Day
        2025-07-04 Independence Day
        2025-09-01 Labor Day
        2025-10-13 Columbus Day
        2025-11-11 Veterans Day
        2025-11-27 Thanksgiving Day
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn us_2026() {
    assert_holidays(
        Country::UnitedStates,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-19 Birthday of Martin Luther King, Jr.
        2026-02-16 Washington's Birthday
        2026-05-25 Memorial Day
        2026-06-19 Juneteenth National Independence Day
        2026-07-03 Independence Day (for 2026-07-04)
        2026-09-07 Labor Day
        2026-10-12 Columbus Day
        2026-11-11 Veterans Day
        2026-11-26 Thanksgiving Day
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn gb_2025() {
    assert_holidays(
        Country::UnitedKingdom,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-05-05 Early May bank holiday
        2025-05-26 Spring bank holiday
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn gb_2026() {
    assert_holidays(
        Country::UnitedKingdom,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-05-04 Early May bank holiday
        2026-05-25 Spring bank holiday
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn de_2025() {
    assert_holidays(
        Country::Germany,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-10-03 Day of German Unity
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_2026() {
    assert_holidays(
        Country::Germany,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-10-03 Day of German Unity
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn fr_2025() {
    assert_holidays(
        Country::France,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-08 Victory in Europe Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-07-14 Bastille Day
        2025-08-15 Assumption Day
        2025-11-01 All Saints' Day
        2025-11-11 Armistice Day
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn fr_2026() {
    assert_holidays(
        Country::France,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-08 Victory in Europe Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-07-14 Bastille Day
        2026-08-15 Assumption Day
        2026-11-01 All Saints' Day
        2026-11-11 Armistice Day
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn nl_2025() {
    assert_holidays(
        Country::Netherlands,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday [observance]
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-04-26 King's Day
        2025-05-05 Liberation Day [observance]
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-12-25 Christmas Day
        2025-12-26 Second Day of Christmas
",
    );
}

#[test]
fn nl_2026() {
    assert_holidays(
        Country::Netherlands,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday [observance]
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-04-27 King's Day
        2026-05-05 Liberation Day [observance]
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-12-25 Christmas Day
        2026-12-26 Second Day of Christmas
",
    );
}

#[test]
fn be_2025() {
    assert_holidays(
        Country::Belgium,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-07-21 Belgian National Day
        2025-08-15 Assumption Day
        2025-11-01 All Saints' Day
        2025-11-11 Armistice Day
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn be_2026() {
    assert_holidays(
        Country::Belgium,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-07-21 Belgian National Day
        2026-08-15 Assumption Day
        2026-11-01 All Saints' Day
        2026-11-11 Armistice Day
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn es_2025() {
    assert_holidays(
        Country::Spain,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-18 Good Friday
        2025-05-01 Labour Day
        2025-08-15 Assumption Day
        2025-10-12 National Day of Spain
        2025-11-01 All Saints' Day
        2025-12-06 Constitution Day
        2025-12-08 Immaculate Conception
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn es_2026() {
    assert_holidays(
        Country::Spain,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-03 Good Friday
        2026-05-01 Labour Day
        2026-08-15 Assumption Day
        2026-10-12 National Day of Spain
        2026-11-01 All Saints' Day
        2026-12-06 Constitution Day
        2026-12-08 Immaculate Conception
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn it_2025() {
    assert_holidays(
        Country::Italy,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-04-25 Liberation Day
        2025-05-01 Labour Day
        2025-06-02 Republic Day
        2025-08-15 Assumption Day
        2025-11-01 All Saints' Day
        2025-12-08 Immaculate Conception
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn it_2026() {
    assert_holidays(
        Country::Italy,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-04-25 Liberation Day
        2026-05-01 Labour Day
        2026-06-02 Republic Day
        2026-08-15 Assumption Day
        2026-10-04 St. Francis of Assisi's Day
        2026-11-01 All Saints' Day
        2026-12-08 Immaculate Conception
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn pt_2025() {
    assert_holidays(
        Country::Portugal,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-03-04 Carnival [observance]
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-25 Freedom Day
        2025-05-01 Labour Day
        2025-06-10 Portugal Day
        2025-06-19 Corpus Christi
        2025-08-15 Assumption Day
        2025-10-05 Republic Day
        2025-11-01 All Saints' Day
        2025-12-01 Restoration of Independence
        2025-12-08 Immaculate Conception
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn pt_2026() {
    assert_holidays(
        Country::Portugal,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-02-17 Carnival [observance]
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-25 Freedom Day
        2026-05-01 Labour Day
        2026-06-04 Corpus Christi
        2026-06-10 Portugal Day
        2026-08-15 Assumption Day
        2026-10-05 Republic Day
        2026-11-01 All Saints' Day
        2026-12-01 Restoration of Independence
        2026-12-08 Immaculate Conception
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn at_2025() {
    assert_holidays(
        Country::Austria,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 National Holiday
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-06-19 Corpus Christi
        2025-08-15 Assumption Day
        2025-10-26 National Day
        2025-11-01 All Saints' Day
        2025-12-08 Immaculate Conception
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn at_2026() {
    assert_holidays(
        Country::Austria,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 National Holiday
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-06-04 Corpus Christi
        2026-08-15 Assumption Day
        2026-10-26 National Day
        2026-11-01 All Saints' Day
        2026-12-08 Immaculate Conception
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn ch_2025() {
    assert_holidays(
        Country::Switzerland,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-05-29 Ascension Day
        2025-08-01 Swiss National Day
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn ch_2026() {
    assert_holidays(
        Country::Switzerland,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-05-14 Ascension Day
        2026-08-01 Swiss National Day
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn ie_2025() {
    assert_holidays(
        Country::Ireland,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-02-03 Saint Brigid's Day
        2025-03-17 Saint Patrick's Day
        2025-04-18 Good Friday [bank]
        2025-04-21 Easter Monday
        2025-05-05 May Day
        2025-06-02 June Holiday
        2025-08-04 August Holiday
        2025-10-27 October Holiday
        2025-12-25 Christmas Day
        2025-12-26 Saint Stephen's Day
",
    );
}

#[test]
fn ie_2026() {
    assert_holidays(
        Country::Ireland,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-02-02 Saint Brigid's Day
        2026-03-17 Saint Patrick's Day
        2026-04-03 Good Friday [bank]
        2026-04-06 Easter Monday
        2026-05-04 May Day
        2026-06-01 June Holiday
        2026-08-03 August Holiday
        2026-10-26 October Holiday
        2026-12-25 Christmas Day
        2026-12-26 Saint Stephen's Day
",
    );
}

#[test]
fn pl_2025() {
    assert_holidays(
        Country::Poland,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-03 Constitution Day
        2025-06-08 Whit Sunday
        2025-06-19 Corpus Christi
        2025-08-15 Assumption Day
        2025-11-01 All Saints' Day
        2025-11-11 Independence Day
        2025-12-24 Christmas Eve
        2025-12-25 Christmas Day
        2025-12-26 Second Day of Christmas
",
    );
}

#[test]
fn pl_2026() {
    assert_holidays(
        Country::Poland,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-03 Constitution Day
        2026-05-24 Whit Sunday
        2026-06-04 Corpus Christi
        2026-08-15 Assumption Day
        2026-11-01 All Saints' Day
        2026-11-11 Independence Day
        2026-12-24 Christmas Eve
        2026-12-25 Christmas Day
        2026-12-26 Second Day of Christmas
",
    );
}

#[test]
fn se_2025() {
    assert_holidays(
        Country::Sweden,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 May Day
        2025-05-29 Ascension Day
        2025-06-06 National Day of Sweden
        2025-06-08 Whit Sunday
        2025-06-20 Midsummer Eve [bank]
        2025-06-21 Midsummer Day
        2025-11-01 All Saints' Day
        2025-12-24 Christmas Eve [bank]
        2025-12-25 Christmas Day
        2025-12-26 Second Day of Christmas
        2025-12-31 New Year's Eve [bank]
",
    );
}

#[test]
fn se_2026() {
    assert_holidays(
        Country::Sweden,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 May Day
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-06-06 National Day of Sweden
        2026-06-19 Midsummer Eve [bank]
        2026-06-20 Midsummer Day
        2026-10-31 All Saints' Day
        2026-12-24 Christmas Eve [bank]
        2026-12-25 Christmas Day
        2026-12-26 Second Day of Christmas
        2026-12-31 New Year's Eve [bank]
",
    );
}

#[test]
fn no_2025() {
    assert_holidays(
        Country::Norway,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-17 Maundy Thursday
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-17 Constitution Day
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-12-24 Christmas Eve [bank]
        2025-12-25 Christmas Day
        2025-12-26 Second Day of Christmas
",
    );
}

#[test]
fn no_2026() {
    assert_holidays(
        Country::Norway,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-02 Maundy Thursday
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-17 Constitution Day
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-12-24 Christmas Eve [bank]
        2026-12-25 Christmas Day
        2026-12-26 Second Day of Christmas
",
    );
}

#[test]
fn dk_2025() {
    assert_holidays(
        Country::Denmark,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-17 Maundy Thursday
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-29 Ascension Day
        2025-05-30 Bank Closing Day [bank]
        2025-06-05 Constitution Day [bank]
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-12-24 Christmas Eve [bank]
        2025-12-25 Christmas Day
        2025-12-26 Second Day of Christmas
        2025-12-31 New Year's Eve [bank]
",
    );
}

#[test]
fn dk_2026() {
    assert_holidays(
        Country::Denmark,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-02 Maundy Thursday
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-14 Ascension Day
        2026-05-15 Bank Closing Day [bank]
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-06-05 Constitution Day [bank]
        2026-12-24 Christmas Eve [bank]
        2026-12-25 Christmas Day
        2026-12-26 Second Day of Christmas
        2026-12-31 New Year's Eve [bank]
",
    );
}

#[test]
fn fi_2025() {
    assert_holidays(
        Country::Finland,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 May Day
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-20 Midsummer Eve [bank]
        2025-06-21 Midsummer Day
        2025-11-01 All Saints' Day
        2025-12-06 Independence Day
        2025-12-24 Christmas Eve [bank]
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn fi_2026() {
    assert_holidays(
        Country::Finland,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 May Day
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-06-19 Midsummer Eve [bank]
        2026-06-20 Midsummer Day
        2026-10-31 All Saints' Day
        2026-12-06 Independence Day
        2026-12-24 Christmas Eve [bank]
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn cz_2025() {
    assert_holidays(
        Country::Czechia,
        None,
        2025,
        "
        2025-01-01 Restoration Day of the Independent Czech State; New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-08 Victory Day
        2025-07-05 Saints Cyril and Methodius Day
        2025-07-06 Jan Hus Day
        2025-09-28 St. Wenceslas Day (Czech Statehood Day)
        2025-10-28 Independent Czechoslovak State Day
        2025-11-17 Struggle for Freedom and Democracy Day
        2025-12-24 Christmas Eve
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn cz_2026() {
    assert_holidays(
        Country::Czechia,
        None,
        2026,
        "
        2026-01-01 Restoration Day of the Independent Czech State; New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-08 Victory Day
        2026-07-05 Saints Cyril and Methodius Day
        2026-07-06 Jan Hus Day
        2026-09-28 St. Wenceslas Day (Czech Statehood Day)
        2026-10-28 Independent Czechoslovak State Day
        2026-11-17 Struggle for Freedom and Democracy Day
        2026-12-24 Christmas Eve
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn gr_2025() {
    assert_holidays(
        Country::Greece,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-03-03 Clean Monday
        2025-03-25 Independence Day and Annunciation
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-06-09 Whit Monday
        2025-08-15 Assumption Day
        2025-10-28 Ochi Day
        2025-12-25 Christmas Day
        2025-12-26 Synaxis of the Theotokos
",
    );
}

#[test]
fn gr_2026() {
    assert_holidays(
        Country::Greece,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-02-23 Clean Monday
        2026-03-25 Independence Day and Annunciation
        2026-04-10 Good Friday
        2026-04-12 Easter Sunday
        2026-04-13 Easter Monday
        2026-05-01 Labour Day
        2026-06-01 Whit Monday
        2026-08-15 Assumption Day
        2026-10-28 Ochi Day
        2026-12-25 Christmas Day
        2026-12-26 Synaxis of the Theotokos
",
    );
}

#[test]
fn ca_2025() {
    assert_holidays(
        Country::Canada,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-05-19 Victoria Day
        2025-07-01 Canada Day
        2025-09-01 Labour Day
        2025-09-30 National Day for Truth and Reconciliation
        2025-10-13 Thanksgiving Day
        2025-11-11 Remembrance Day
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn ca_2026() {
    assert_holidays(
        Country::Canada,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-05-18 Victoria Day
        2026-07-01 Canada Day
        2026-09-07 Labour Day
        2026-09-30 National Day for Truth and Reconciliation
        2026-10-12 Thanksgiving Day
        2026-11-11 Remembrance Day
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn au_2025() {
    assert_holidays(
        Country::Australia,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-27 Australia Day (for 2025-01-26)
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-04-25 Anzac Day
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn au_2026() {
    assert_holidays(
        Country::Australia,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-26 Australia Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-04-25 Anzac Day
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn br_2025() {
    assert_holidays(
        Country::Brazil,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-03-03 Carnival Monday [bank]
        2025-03-04 Carnival Tuesday [bank]
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Tiradentes' Day
        2025-05-01 Labour Day
        2025-06-19 Corpus Christi [bank]
        2025-09-07 Independence Day
        2025-10-12 Our Lady of Aparecida
        2025-11-02 All Souls' Day
        2025-11-15 Republic Proclamation Day
        2025-11-20 National Day of Zumbi and Black Consciousness
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn br_2026() {
    assert_holidays(
        Country::Brazil,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-02-16 Carnival Monday [bank]
        2026-02-17 Carnival Tuesday [bank]
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-21 Tiradentes' Day
        2026-05-01 Labour Day
        2026-06-04 Corpus Christi [bank]
        2026-09-07 Independence Day
        2026-10-12 Our Lady of Aparecida
        2026-11-02 All Souls' Day
        2026-11-15 Republic Proclamation Day
        2026-11-20 National Day of Zumbi and Black Consciousness
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn mx_2025() {
    assert_holidays(
        Country::Mexico,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-02-03 Constitution Day
        2025-03-17 Benito Juárez's Birthday
        2025-04-17 Maundy Thursday [bank]
        2025-04-18 Good Friday [bank]
        2025-05-01 Labour Day
        2025-09-16 Independence Day
        2025-11-02 All Souls' Day [bank]
        2025-11-17 Revolution Day
        2025-12-12 Our Lady of Guadalupe [bank]
        2025-12-25 Christmas Day
",
    );
}

#[test]
fn mx_2026() {
    assert_holidays(
        Country::Mexico,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-02-02 Constitution Day
        2026-03-16 Benito Juárez's Birthday
        2026-04-02 Maundy Thursday [bank]
        2026-04-03 Good Friday [bank]
        2026-05-01 Labour Day
        2026-09-16 Independence Day
        2026-11-02 All Souls' Day [bank]
        2026-11-16 Revolution Day
        2026-12-12 Our Lady of Guadalupe [bank]
        2026-12-25 Christmas Day
",
    );
}

#[test]
fn jp_2025() {
    assert_holidays(
        Country::Japan,
        None,
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-13 Coming of Age Day
        2025-02-11 National Foundation Day
        2025-02-23 The Emperor's Birthday
        2025-02-24 Substitute Holiday (for 2025-02-23)
        2025-03-20 Vernal Equinox Day
        2025-04-29 Showa Day
        2025-05-03 Constitution Memorial Day
        2025-05-04 Greenery Day
        2025-05-05 Children's Day
        2025-05-06 Substitute Holiday (for 2025-05-04)
        2025-07-21 Marine Day
        2025-08-11 Mountain Day
        2025-09-15 Respect for the Aged Day
        2025-09-23 Autumnal Equinox Day
        2025-10-13 Sports Day
        2025-11-03 Culture Day
        2025-11-23 Labour Thanksgiving Day
        2025-11-24 Substitute Holiday (for 2025-11-23)
",
    );
}

#[test]
fn jp_2026() {
    assert_holidays(
        Country::Japan,
        None,
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-12 Coming of Age Day
        2026-02-11 National Foundation Day
        2026-02-23 The Emperor's Birthday
        2026-03-20 Vernal Equinox Day
        2026-04-29 Showa Day
        2026-05-03 Constitution Memorial Day
        2026-05-04 Greenery Day
        2026-05-05 Children's Day
        2026-05-06 Substitute Holiday (for 2026-05-03)
        2026-07-20 Marine Day
        2026-08-11 Mountain Day
        2026-09-21 Respect for the Aged Day
        2026-09-22 Citizens' Holiday
        2026-09-23 Autumnal Equinox Day
        2026-10-12 Sports Day
        2026-11-03 Culture Day
        2026-11-23 Labour Thanksgiving Day
",
    );
}

#[test]
fn in_2025() {
    assert_holidays(
        Country::India,
        None,
        2025,
        "
        2025-01-26 Republic Day
        2025-08-15 Independence Day
        2025-10-02 Gandhi Jayanti
",
    );
}

#[test]
fn in_2026() {
    assert_holidays(
        Country::India,
        None,
        2026,
        "
        2026-01-26 Republic Day
        2026-08-15 Independence Day
        2026-10-02 Gandhi Jayanti
",
    );
}

#[test]
fn gb_eng_2025() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("ENG"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-05 Early May bank holiday
        2025-05-26 Spring bank holiday
        2025-08-25 Summer bank holiday
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn gb_eng_2026() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("ENG"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-04 Early May bank holiday
        2026-05-25 Spring bank holiday
        2026-08-31 Summer bank holiday
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn gb_sct_2025() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("SCT"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-02 2nd January
        2025-04-18 Good Friday
        2025-05-05 Early May bank holiday
        2025-05-26 Spring bank holiday
        2025-08-04 Summer bank holiday
        2025-12-01 St Andrew's Day (for 2025-11-30)
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn gb_sct_2026() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("SCT"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-02 2nd January
        2026-04-03 Good Friday
        2026-05-04 Early May bank holiday
        2026-05-25 Spring bank holiday
        2026-06-15 World Cup bank holiday
        2026-08-03 Summer bank holiday
        2026-11-30 St Andrew's Day
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn gb_nir_2025() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("NIR"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-03-17 St Patrick's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-05 Early May bank holiday
        2025-05-26 Spring bank holiday
        2025-07-14 Battle of the Boyne (Orangemen's Day) (for 2025-07-12)
        2025-08-25 Summer bank holiday
        2025-12-25 Christmas Day
        2025-12-26 Boxing Day
",
    );
}

#[test]
fn gb_nir_2026() {
    assert_holidays(
        Country::UnitedKingdom,
        Some("NIR"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-03-17 St Patrick's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-04 Early May bank holiday
        2026-05-25 Spring bank holiday
        2026-07-13 Battle of the Boyne (Orangemen's Day) (for 2026-07-12)
        2026-08-31 Summer bank holiday
        2026-12-25 Christmas Day
        2026-12-28 Boxing Day (for 2026-12-26)
",
    );
}

#[test]
fn de_by_2025() {
    assert_holidays(
        Country::Germany,
        Some("BY"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-01-06 Epiphany
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-06-19 Corpus Christi
        2025-10-03 Day of German Unity
        2025-11-01 All Saints' Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_by_2026() {
    assert_holidays(
        Country::Germany,
        Some("BY"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-01-06 Epiphany
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-06-04 Corpus Christi
        2026-10-03 Day of German Unity
        2026-11-01 All Saints' Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_be_2025() {
    assert_holidays(
        Country::Germany,
        Some("BE"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-03-08 International Women's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-08 Day of Liberation
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-10-03 Day of German Unity
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_be_2026() {
    assert_holidays(
        Country::Germany,
        Some("BE"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-03-08 International Women's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-10-03 Day of German Unity
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_bb_2025() {
    assert_holidays(
        Country::Germany,
        Some("BB"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-20 Easter Sunday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-08 Whit Sunday
        2025-06-09 Whit Monday
        2025-10-03 Day of German Unity
        2025-10-31 Reformation Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_bb_2026() {
    assert_holidays(
        Country::Germany,
        Some("BB"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-05 Easter Sunday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-24 Whit Sunday
        2026-05-25 Whit Monday
        2026-10-03 Day of German Unity
        2026-10-31 Reformation Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_sn_2025() {
    assert_holidays(
        Country::Germany,
        Some("SN"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-10-03 Day of German Unity
        2025-10-31 Reformation Day
        2025-11-19 Repentance and Prayer Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_sn_2026() {
    assert_holidays(
        Country::Germany,
        Some("SN"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-10-03 Day of German Unity
        2026-10-31 Reformation Day
        2026-11-18 Repentance and Prayer Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_th_2025() {
    assert_holidays(
        Country::Germany,
        Some("TH"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-09-20 World Children's Day
        2025-10-03 Day of German Unity
        2025-10-31 Reformation Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_th_2026() {
    assert_holidays(
        Country::Germany,
        Some("TH"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-09-20 World Children's Day
        2026-10-03 Day of German Unity
        2026-10-31 Reformation Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_nw_2025() {
    assert_holidays(
        Country::Germany,
        Some("NW"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-06-19 Corpus Christi
        2025-10-03 Day of German Unity
        2025-11-01 All Saints' Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn de_nw_2026() {
    assert_holidays(
        Country::Germany,
        Some("NW"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-06-04 Corpus Christi
        2026-10-03 Day of German Unity
        2026-11-01 All Saints' Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}

#[test]
fn fr_am_2025() {
    assert_holidays(
        Country::France,
        Some("AM"),
        2025,
        "
        2025-01-01 New Year's Day
        2025-04-18 Good Friday
        2025-04-21 Easter Monday
        2025-05-01 Labour Day
        2025-05-08 Victory in Europe Day
        2025-05-29 Ascension Day
        2025-06-09 Whit Monday
        2025-07-14 Bastille Day
        2025-08-15 Assumption Day
        2025-11-01 All Saints' Day
        2025-11-11 Armistice Day
        2025-12-25 Christmas Day
        2025-12-26 St. Stephen's Day
",
    );
}

#[test]
fn fr_am_2026() {
    assert_holidays(
        Country::France,
        Some("AM"),
        2026,
        "
        2026-01-01 New Year's Day
        2026-04-03 Good Friday
        2026-04-06 Easter Monday
        2026-05-01 Labour Day
        2026-05-08 Victory in Europe Day
        2026-05-14 Ascension Day
        2026-05-25 Whit Monday
        2026-07-14 Bastille Day
        2026-08-15 Assumption Day
        2026-11-01 All Saints' Day
        2026-11-11 Armistice Day
        2026-12-25 Christmas Day
        2026-12-26 St. Stephen's Day
",
    );
}
