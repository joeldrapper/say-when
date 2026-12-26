//! Repeats with days left out, "every weekday except fridays", however
//! that's said, and the days of the week from one to another.

use say_when::{Calendar, Day, DayOff, EventContext, Options, Reader, Time};

fn today() -> Day {
    Day::parse("2026-12-26").unwrap()
}

/// The rule a phrase reads as first, or nothing.
fn rule(text: &str) -> String {
    Reader::new(Options::default())
        .repeats(text, today(), today())
        .first()
        .map(|reading| reading.repeat.rule.to_string())
        .unwrap_or_default()
}

/// An event's title and its rule.
fn event(text: &str) -> (String, String) {
    let context = EventContext::new(today(), Time::new(9, 0).unwrap());
    let event = Reader::new(Options::default()).event(text, &context);
    let rule = event.repeat.map(|reading| reading.repeat.rule.to_string());
    (event.title, rule.unwrap_or_default())
}

const TO_THURSDAY: &str = "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH";

#[test]
fn leaves_days_out_however_it_is_said() {
    for text in [
        "every week day apart except fridays",
        "Every week day apart except Fridays",
        "every week day except fridays",
        "every weekday except friday",
        "every weekday, except on fridays",
        "every weekday (except fridays)",
        "every weekday apart from fridays",
        "every weekday aside from fridays",
        "every weekday other than friday",
        "every weekday but not fridays",
        "every weekday and not fridays",
        "every weekday except for fridays",
        "every weekday excluding fridays",
        "every weekday without fridays",
        "every weekday minus friday",
        "every weekday save for fridays",
        "every weekday unless it's friday",
        "weekdays, no fridays",
        "every week on weekdays except friday",
        "every monday to friday except friday",
        "every day except weekends and fridays",
        "every day except friday to sunday",
        "everyday except fridays or weekends",
        "every day of the week but friday, saturday and sunday",
    ] {
        assert_eq!(rule(text), TO_THURSDAY, "{text}");
        // "Everyday" may be what an event's called.
        if !text.starts_with("everyday") {
            assert_eq!(event(&format!("Gym {text}")), ("Gym".into(), TO_THURSDAY.into()), "{text}");
        }
    }
    assert_eq!(rule("every day except sunday and monday"), "FREQ=WEEKLY;BYDAY=TU,WE,TH,FR,SA");
}

#[test]
fn leaves_out_bank_holidays() {
    assert_eq!(
        rule("every weekday except bank holidays"),
        "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR;X-SKIP-DAYS-OFF=TRUE"
    );
    assert_eq!(
        rule("every weekday except fridays and bank holidays"),
        format!("{TO_THURSDAY};X-SKIP-DAYS-OFF=TRUE")
    );
    assert_eq!(rule("every day but not on public holidays"), "FREQ=DAILY;X-SKIP-DAYS-OFF=TRUE");
}

#[test]
fn leaves_out_only_days_that_are_there_and_never_all() {
    for text in [
        "every friday except sunday",
        "every weekend except weekends",
        "every friday save the receipts",
        "every friday without",
    ] {
        assert_eq!(rule(text), "", "{text}");
    }
}

#[test]
fn repeats_from_one_day_of_the_week_to_another() {
    for text in
        ["monday to thursday", "every mon-thu", "mon – thu", "every monday through thursday"]
    {
        assert_eq!(rule(text), TO_THURSDAY, "{text}");
    }
    let and_saturday = format!("{TO_THURSDAY},SA");
    for text in ["every mon-thu and sat", "mon to thu, sat", "every mon and tue to thu and sat"] {
        assert_eq!(rule(text), and_saturday, "{text}");
    }
    assert_eq!(event("Gym every mon-thu and sat"), ("Gym".into(), and_saturday));
    assert_eq!(rule("every day except mon-wed and sat"), "FREQ=WEEKLY;BYDAY=TH,FR,SU");
    assert_eq!(rule("every wed and weekends"), "FREQ=WEEKLY;BYDAY=WE,SA,SU");
    assert_eq!(rule("mon to thu and weekends"), format!("{TO_THURSDAY},SA,SU"));
    assert_eq!(rule("every fri-mon"), "FREQ=WEEKLY;BYDAY=MO,FR,SA,SU");
    // To a day that isn't one of the week, it's when it stops.
    assert_eq!(rule("every wed to 27 jan"), "FREQ=WEEKLY;BYDAY=WE;UNTIL=20270127");
}

#[test]
fn reads_week_day_as_two_words() {
    let weekdays = "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR";
    assert_eq!(rule("every week day"), weekdays);
    assert_eq!(rule("every week day morning"), weekdays);
    assert_eq!(rule("every week end"), "FREQ=WEEKLY;BYDAY=SA,SU");
    // When it stops, not weekends.
    assert_eq!(rule("every week ends 5 jan"), "FREQ=WEEKLY;BYDAY=SA;UNTIL=20270105");
}

#[test]
fn leaves_an_events_title_alone() {
    let gym = |rule: &str| ("Gym".to_string(), rule.to_string());
    assert_eq!(event("Gym every week day apart except fridays"), gym(TO_THURSDAY));
    assert_eq!(event("Gym every mon-thu at 7"), gym(TO_THURSDAY));
    let weekly = "FREQ=WEEKLY;BYDAY=SA";
    assert_eq!(event("School every week day trip"), ("School day trip".into(), weekly.into()));
    assert_eq!(event("Report every week end of day"), ("Report end of day".into(), weekly.into()));
    // The day's part of what it is, and not one it repeats on or leaves out.
    for (text, title, days) in [
        ("Ferry every friday to Sun Island", "Ferry to Sun Island", "FR"),
        ("Flight every mon to sun city", "Flight to sun city", "MO"),
        ("Lesson every thursday to Mon Ami", "", "TH"),
        ("Visit every monday to Th Jones", "Visit to Th Jones", "MO"),
        ("Every friday to Sunday's Kitchen", "To Sunday's Kitchen", "FR"),
        ("Every weekday save Friday's receipts", "Save Friday's receipts", "MO,TU,WE,TH,FR"),
        ("Every week day surgery", "Day surgery", "SA"),
        ("Gym every Mon to Thu", "Gym", "MO,TU,WE,TH"),
        ("Every Mon to Thu swim", "Swim", "MO,TU,WE,TH"),
        ("Gym every weekday without friday stretch", "Gym stretch", "MO,TU,WE,TH"),
        ("Every mon to thu swim", "Swim", "MO,TU,WE,TH"),
        ("Every monday to friday stand up", "Stand up", "MO,TU,WE,TH,FR"),
        ("Every weekday, no fridays: stretch", "", "MO,TU,WE,TH"),
    ] {
        let (read, rule) = event(text);
        assert_eq!(rule, format!("FREQ=WEEKLY;BYDAY={days}"), "{text}");
        assert!(title.is_empty() || read == title, "{text}: {read}");
    }
    assert_eq!(event("Gym every day without sat nav").1, "FREQ=DAILY");
    assert_eq!(event("Gym every day save wed photos").1, "FREQ=DAILY");
    assert_eq!(event("Every friday save the receipts").0, "Save the receipts");
}

#[test]
fn reads_a_long_list_of_days_quickly() {
    let days = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let list: Vec<&str> = days.iter().copied().cycle().take(200).collect();
    assert_eq!(rule(&format!("every day except {} x", list.join(" and "))), "");
}

#[test]
fn a_weekend_is_not_a_bank_holiday() {
    let off = |day: &str, name: &str| DayOff::new(Day::parse(day).unwrap(), Some(name));
    let calendar = Calendar {
        days_off: vec![off("2027-01-01", "New Year"), off("2027-01-03", "A Sunday off")],
        ..Calendar::default()
    };
    let reader = Reader::new(Options::default()).with_calendar(calendar);
    let next = |text: &str, from: &str| {
        let from = Day::parse(from).unwrap();
        let readings = reader.repeats(text, from, from);
        readings[0].next.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    assert_eq!(
        next("every day except bank holidays", "2026-12-31"),
        ["2026-12-31", "2027-01-02", "2027-01-04", "2027-01-05"]
    );
    assert_eq!(
        next("every weekend except bank holidays", "2027-01-01"),
        ["2027-01-02", "2027-01-09", "2027-01-10", "2027-01-16"]
    );
    assert_eq!(
        next("every working day", "2026-12-31"),
        ["2026-12-31", "2027-01-04", "2027-01-05", "2027-01-06"]
    );
}

#[test]
fn says_that_bank_holidays_are_left_out() {
    let reader = Reader::new(Options::default());
    for (text, said) in [
        ("every friday except bank holidays", "Every Friday but bank holidays"),
        ("every weekend except bank holidays", "Every weekend but bank holidays"),
        ("every weekday except bank holidays", "Every working day"),
        (
            "every working day except fridays",
            "Every Monday, Tuesday, Wednesday and Thursday but bank holidays",
        ),
        ("every other friday except bank holidays", "Every 2 weeks on Friday but bank holidays"),
    ] {
        let reading = &reader.repeats(text, today(), today())[0];
        assert_eq!(reading.how, said, "{text}");
        // And it's read back as the same.
        assert_eq!(rule(said), reading.repeat.rule.to_string(), "{said}");
    }
}
