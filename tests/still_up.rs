//! What's said between midnight and when someone's day ends, by someone who
//! hasn't been to bed: "tomorrow" is the day they'll wake up to.

use say_when::{Day, EventContext, Options, Reader, Time};

fn day(text: &str) -> Day {
    Day::parse(text).expect("a day")
}

fn at(hour: u32, minute: u32) -> Time {
    Time::new(hour, minute).expect("a time")
}

/// A reader for someone up in the first hours of a day, whose own ends at
/// 3am.
fn up_on(today: &str) -> Reader {
    Reader::new(Options::default()).still_up(day(today), at(3, 0))
}

// Friday, an hour after Christmas Eve ended.
const FRIDAY: &str = "2026-12-25";
const MONDAY: &str = "2026-12-28";

/// Each day a phrase might mean, the likeliest first.
fn days(today: &str, text: &str) -> Vec<String> {
    up_on(today).days(text, day(today)).iter().map(|reading| reading.day.to_string()).collect()
}

#[test]
fn days_to_come_are_counted_from_the_day_that_hasnt_ended() {
    for (today, text, expected) in [
        // The day it is once they've slept, or else the calendar's.
        (FRIDAY, "tomorrow", &["2026-12-25", "2026-12-26"][..]),
        (FRIDAY, "the day after tomorrow", &["2026-12-26", "2026-12-27"]),
        (FRIDAY, "tomorrow week", &["2027-01-01", "2027-01-02"]),
        (FRIDAY, "in 2 days", &["2026-12-26", "2026-12-27"]),
        (FRIDAY, "in a week", &["2026-12-31", "2027-01-01"]),
        (FRIDAY, "friday", &["2026-12-25", "2027-01-01"]),
        (FRIDAY, "this friday", &["2026-12-25", "2027-01-01"]),
        (MONDAY, "next week", &["2026-12-28", "2027-01-04"]),
        (MONDAY, "next weekend", &["2027-01-02", "2027-01-09"]),
        ("2027-01-01", "next month", &["2027-01-01", "2027-02-01"]),
        // The same either way.
        (FRIDAY, "saturday", &["2026-12-26"]),
        (FRIDAY, "thursday", &["2026-12-31"]),
        (FRIDAY, "next week", &["2026-12-28"]),
        // The calendar's, whoever's up.
        (FRIDAY, "today", &["2026-12-25"]),
        (FRIDAY, "in 0 days", &["2026-12-25"]),
        (FRIDAY, "a week today", &["2027-01-01"]),
        (FRIDAY, "24 december", &["2027-12-24"]),
        (FRIDAY, "26 december", &["2026-12-26"]),
        (FRIDAY, "christmas", &["2026-12-25"]),
        (FRIDAY, "yesterday", &["2026-12-24"]),
        (FRIDAY, "2 days ago", &["2026-12-23"]),
        (FRIDAY, "last thursday", &["2026-12-31", "2026-12-24"]),
        (MONDAY, "this weekend", &["2027-01-02"]),
        (MONDAY, "the end of this week", &["2027-01-01", "2027-01-03"]),
    ] {
        assert_eq!(days(today, text), expected, "{text:?} on {today}");
    }
}

#[test]
fn only_that_day_is_read_so() {
    let reader = up_on(FRIDAY);
    let next = day("2026-12-26");
    let read = reader.days("tomorrow", next);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].day, day("2026-12-27"));
}

#[test]
fn a_picker_offers_both() {
    let said = |typed: &str| -> Vec<(String, Option<String>)> {
        up_on(FRIDAY)
            .suggest_days(typed, day(FRIDAY))
            .into_iter()
            .map(|each| (each.day.to_string(), each.name))
            .collect()
    };
    let named = |day: &str, name: &str| (day.to_string(), Some(name.to_string()));
    assert_eq!(said("tomorrow"), [named("2026-12-25", "Today"), named("2026-12-26", "Saturday")]);
    assert_eq!(said("tom"), said("tomorrow"));
    assert_eq!(
        said("t")[..3],
        [
            named("2026-12-25", "Today"),
            named("2026-12-26", "Saturday"),
            named("2026-12-29", "Tuesday")
        ]
    );
    assert_eq!(
        said("in 2 days"),
        [named("2026-12-26", "In 2 days"), ("2026-12-27".to_string(), None)]
    );
    // A number is offered once for each thing it might count.
    assert_eq!(
        said("2"),
        [
            ("2027-01-02".to_string(), None),
            named("2026-12-26", "In 2 days"),
            named("2027-01-07", "In 2 weeks"),
            named("2027-02-24", "In 2 months"),
            named("2028-12-24", "In 2 years"),
        ]
    );
    // The day they mean stays first, when the calendar has both.
    let monday = up_on(MONDAY).suggest_days("next friday", day(MONDAY));
    assert_eq!(
        monday.iter().map(|each| each.day.to_string()).collect::<Vec<_>>(),
        ["2027-01-01", "2027-01-08"]
    );
    // Not a day that's gone.
    assert_eq!(said("24")[0], ("2027-01-24".to_string(), None));
}

#[test]
fn an_event_is_on_the_day_theyll_wake_up_to() {
    let today = day(FRIDAY);
    let mut context = EventContext::new(today, at(9, 0));
    context.now = Some(at(1, 0));
    for (text, start, time, other) in [
        ("Lunch tomorrow at 1", FRIDAY, at(13, 0), Some("2026-12-26")),
        ("Drinks tonight at 8", FRIDAY, at(20, 0), None),
        ("Call in 2 hours", FRIDAY, at(3, 0), None),
        // The night to come, not the one it still is.
        ("Taxi tomorrow at 1am", "2026-12-26", at(1, 0), Some(FRIDAY)),
        ("Taxi in 2 days at 1am", "2026-12-27", at(1, 0), Some("2026-12-26")),
        ("Taxi friday at 1am", "2027-01-01", at(1, 0), Some(FRIDAY)),
        ("Taxi in 1 working day at 1am", "2026-12-28", at(1, 0), Some(FRIDAY)),
        ("Taxi tomorrow at 4am", FRIDAY, at(4, 0), Some("2026-12-26")),
    ] {
        let read = up_on(FRIDAY).event(text, &context);
        assert_eq!((read.start_day, read.start_time), (day(start), Some(time)), "{text:?}");
        assert_eq!(read.others, other.map(day).into_iter().collect::<Vec<_>>(), "{text:?}");
    }
    // "At midnight" is as that day ends, or the calendar's, or as it starts.
    let read = up_on(FRIDAY).event("Fireworks tomorrow at midnight", &context);
    assert_eq!((read.start_day, read.start_time), (day("2026-12-26"), Some(at(0, 0))));
    assert_eq!(read.others, [day("2026-12-27"), today]);
    // And so is one from a time to another.
    let saturday = "2026-12-26";
    for (text, start, from, end, to) in [
        ("Taxi tomorrow 1am-2am", saturday, 1, saturday, 2),
        ("Taxi tomorrow at 1am to tomorrow at 2am", saturday, 1, saturday, 2),
        ("Taxi tomorrow 1am to 4am", saturday, 1, saturday, 4),
        ("Party tomorrow 9pm to 1am", FRIDAY, 21, saturday, 1),
        ("Work tomorrow 9am-5pm", FRIDAY, 9, FRIDAY, 17),
    ] {
        let read = up_on(FRIDAY).event(text, &context);
        assert_eq!((read.start_day, read.start_time), (day(start), Some(at(from, 0))), "{text:?}");
        assert_eq!((read.end_day, read.end_time), (day(end), Some(at(to, 0))), "{text:?}");
    }
    // A week goes on with its first day.
    context.today = day(MONDAY);
    for text in ["Work next week at 1am", "Work all next week at 1am"] {
        let read = up_on(MONDAY).event(text, &context);
        assert_eq!((read.start_day, read.end_day), (day("2027-01-04"), day("2027-01-10")));
    }
    // And a month ends when it does.
    let first = "2027-02-01";
    let read = up_on(first).when("next month at 1am", day(first)).expect("a month");
    assert_eq!((read.start_day, read.end_day), (day("2027-03-01"), day("2027-03-31")));
    context.today = today;
    let read = up_on(FRIDAY).event("Run every day from tomorrow at 7", &context);
    assert_eq!(read.start_day, today);
    // A range's other end is counted from its first.
    let read = up_on(FRIDAY).event("Camping tomorrow to sunday", &context);
    assert_eq!((read.start_day, read.end_day), (today, day("2026-12-27")));
}

#[test]
fn a_week_said_is_the_one_theyll_wake_up_in() {
    let span = up_on(MONDAY).span("next week", day(MONDAY)).expect("a week");
    assert_eq!((span.first, span.last), (day(MONDAY), day("2027-01-03")));
}
