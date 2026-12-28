//! How figures of different units become one score: per criterion the share of
//! the other companies each beats, a tie counting half, and the weighted mean
//! of the shares. Why is the record's "How figures of different units become
//! one score". Every number is exact until analyze's one writer writes it.

use super::{Kept, Only, Order, Placed, Scored, Unplaced, Weighed};
use crate::arithmetic::Number;

/// The order of the companies `kept`, each with its figure on every one of
/// `criteria`. A figure's notes are handed on beside it and read by nothing
/// here.
pub(super) fn order(criteria: &[Weighed], kept: Vec<Kept>) -> Order {
    if kept.is_empty() {
        return Order::Scored(Vec::new());
    }
    if let [(company, figures)] = kept.as_slice() {
        return Order::Only(Only {
            company: company.clone(),
            figures: criteria
                .iter()
                .zip(figures)
                .map(|(criterion, figure)| Unplaced {
                    metric: criterion.metric.into(),
                    figure: figure.stored.clone(),
                    notes: figure.notes.clone(),
                })
                .collect(),
        });
    }

    let columns: Vec<Vec<Number>> = criteria
        .iter()
        .enumerate()
        .map(|(at, _)| {
            let placed: Vec<&Number> = kept
                .iter()
                .map(|(_, figures)| &figures[at].placed)
                .collect();
            shares(&placed)
        })
        .collect();
    let weights = criteria
        .iter()
        .fold(Number::zero(), |sum, criterion| sum.plus(&criterion.weight));
    let scores: Vec<Number> = kept
        .iter()
        .enumerate()
        .map(|(company, _)| {
            criteria
                .iter()
                .zip(&columns)
                .fold(Number::zero(), |sum, (criterion, shares)| {
                    sum.plus(&criterion.weight.times(&shares[company]))
                })
                .divided(&weights)
                .expect("every weight is above zero")
        })
        .collect();

    let mut by_score: Vec<usize> = (0..kept.len()).collect();
    by_score.sort_by(|one, other| {
        scores[*other]
            .cmp(&scores[*one])
            .then_with(|| kept[*one].0.cik.cmp(&kept[*other].0.cik))
    });
    let places = by_score.iter().enumerate().scan(0, |place, (at, company)| {
        let tied = at > 0 && scores[by_score[at - 1]] == scores[*company];
        if !tied {
            *place = at + 1;
        }
        Some(*place)
    });

    Order::Scored(
        by_score
            .iter()
            .zip(places)
            .map(|(company, place)| {
                let (read, figures) = &kept[*company];
                Scored {
                    place,
                    company: read.clone(),
                    score: scores[*company].written(),
                    criteria: criteria
                        .iter()
                        .zip(figures)
                        .zip(&columns)
                        .map(|((criterion, figure), shares)| Placed {
                            metric: criterion.metric.into(),
                            figure: figure.stored.clone(),
                            notes: figure.notes.clone(),
                            share: shares[*company].written(),
                        })
                        .collect(),
                }
            })
            .collect(),
    )
}

/// Each company's share on one criterion, in the order `placed` holds them,
/// where there are two or more: its rank, 1 the worst and tied companies
/// each taking the mean of the positions they fill, less one, over one less
/// than the number of companies.
fn shares(placed: &[&Number]) -> Vec<Number> {
    let mut worst_first: Vec<usize> = (0..placed.len()).collect();
    worst_first.sort_by(|one, other| placed[*one].cmp(placed[*other]));
    let others = count(placed.len() - 1);

    let mut shares = vec![Number::zero(); placed.len()];
    let mut filled = 0;
    for tied in worst_first.chunk_by(|one, other| placed[*one] == placed[*other]) {
        let positions = (filled + 1..=filled + tied.len()).map(count);
        let rank = positions
            .fold(Number::zero(), |sum, position| sum.plus(&position))
            .divided(&count(tied.len()))
            .expect("a tie holds at least one company");
        let share = rank
            .minus(&Number::one())
            .divided(&others)
            .expect("two or more companies are scored");
        for company in tied {
            shares[*company] = share.clone();
        }
        filled += tied.len();
    }
    shares
}

/// `count` as a number, read from its decimal characters.
fn count(count: usize) -> Number {
    Number::read(&count.to_string())
        .expect("a count's decimal characters are in the reading grammar")
}
