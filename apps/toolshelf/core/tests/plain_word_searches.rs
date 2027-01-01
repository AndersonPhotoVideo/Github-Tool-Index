//! Plain-word searches: what a person types before they know a tool's name.
//! Each was written from a tool's entry without seeing its `use_when` phrases.
//!
//! The fixture has one search per line: `tuned` or `unseen`, the right tools
//! split by `|`, and the search. The `tuned` ones chose the weights in
//! `Ranked::evidence`, with the 72 one-tool jobs in `held_out_jobs.rs`. No rule
//! or weight was chosen on the `unseen` ones, so they are the honest number.
//! If you change the ranking, judge it on the `tuned` rows and do not tune to
//! the `unseen` ones.

use shelf_core::{bundled_tools, fused_ranked, near_misses, relevant_order, Ranked};

const SEARCHES: &str = include_str!("fixtures/plain_word_searches.tsv");
/// Everyday jobs nothing on the shelf does, one per line.
const OFF_SHELF: &str = include_str!("fixtures/off_shelf_jobs.txt");
/// What route_tool offers unless the caller asks for more.
const PICKS: usize = 5;

/// Where the right tool landed: 1 is first, 0 is not offered. And whether it
/// was offered or listed in `also_consider`.
fn place(tools: &[shelf_core::Tool], want: &[&str], query: &str) -> (usize, bool, String) {
    let ranked = fused_ranked(tools, query);
    let confidence = |index: usize| {
        ranked
            .iter()
            .find(|row| row.index == index)
            .and_then(Ranked::confidence)
            .expect("the meaning model is built in")
    };
    let picks: Vec<usize> = relevant_order(tools, query)
        .into_iter()
        .filter(|index| confidence(*index) >= Ranked::FIT_LINE)
        .take(PICKS)
        .collect();
    let right = |index: &usize| want.contains(&tools[*index].name.as_str());
    let first = picks.iter().position(right).map_or(0, |at| at + 1);
    let unsure = picks.first().is_none_or(|top| confidence(*top) <= Ranked::NAMED_CAP);
    let shown = first > 0 || (unsure && near_misses(tools, &ranked, &picks, "").iter().any(right));
    let got = picks.first().map_or("nothing", |top| tools[*top].name.as_str()).to_string();
    (first, shown, got)
}

/// Runs every search, split over the processors.
fn run_all<T: Sync, R: Send>(rows: &[T], run: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let size = rows.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()));
    std::thread::scope(|scope| {
        let parts: Vec<_> = rows
            .chunks(size)
            .map(|part| scope.spawn(|| part.iter().map(&run).collect::<Vec<R>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("a search panicked")).collect()
    })
}

#[test]
fn plain_words_find_the_right_tool() {
    let tools = bundled_tools();
    let rows: Vec<(&str, Vec<&str>, &str)> = SEARCHES
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut cells = line.trim_end().split('\t');
            let mut cell = || cells.next().expect("three cells per line");
            (cell(), cell().split('|').collect(), cell())
        })
        .collect();
    for (_, want, query) in &rows {
        for name in want {
            assert!(tools.iter().any(|tool| tool.name == *name), "{query:?} wants {name}, not on the shelf");
        }
    }
    let places = run_all(&rows, |(_, want, query)| place(&tools, want, query));

    for ((_, want, query), (first, shown, got)) in rows.iter().zip(&places) {
        if *first != 1 {
            println!("  MISS {query:?}: got {got}, want {want:?} (place {first}, shown {shown})");
        }
    }
    for set in ["tuned", "unseen"] {
        let of: Vec<&(usize, bool, String)> =
            rows.iter().zip(&places).filter(|(row, _)| row.0 == set).map(|(_, place)| place).collect();
        let first = of.iter().filter(|(first, ..)| *first == 1).count();
        let shown = of.iter().filter(|(_, shown, _)| *shown).count();
        println!("{set}: first {first}/{}  shown {shown}/{}", of.len(), of.len());
        // Before the phrases: 46% first and 64% shown on the unseen set.
        // After them: 70% and 95%. The floors leave room for a few more tools.
        assert!(first * 100 >= of.len() * 66, "{set}: first {first}/{}", of.len());
        assert!(shown * 100 >= of.len() * 93, "{set}: shown {shown}/{}", of.len());
    }
}

/// A wrong pick is worse than an honest gap. Search still gives one for a few
/// everyday jobs that share words with a phrase ("write a letter to my
/// landlord" and "write cover letters"). It must not become common.
#[test]
fn jobs_nothing_on_the_shelf_does_rarely_get_a_pick() {
    let tools = bundled_tools();
    let jobs: Vec<&str> = OFF_SHELF.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let got = run_all(&jobs, |job| place(&tools, &[], job).2);
    let wrong: Vec<_> = jobs.iter().zip(&got).filter(|(_, got)| *got != "nothing").collect();
    println!("off the shelf: {} of {} got a pick: {wrong:?}", wrong.len(), jobs.len());
    // 2 of 120 before the phrases, 6 after them.
    assert!(wrong.len() * 100 <= jobs.len() * 5, "{wrong:?}");
}
