//! The default ranking: a preset a caller hands [`rank`](crate::rank::rank),
//! and not a setting. It is no field of [`Settings`](super::Settings), so the
//! premises analyze records with a result never name it; an answer keeps the
//! request it was made under, and with it the criteria used. Which criteria,
//! directions and weights, and why, is
//! `docs/adr/which-criteria-the-default-composite-weighs.md`'s.
//!
//! Source, named as the record names it: Asness, C. S., Frazzini, A., and
//! Pedersen, L. H., "Quality Minus Junk", *Review of Accounting Studies*
//! 24(1), 2019. Read from the publisher's version at
//! <https://research-api.cbs.dk/ws/portalfiles/portal/60211462/lasse_heje_pedersen_et_al_quality_minus_junk_publishersversion.pdf>,
//! 80 pages, 2,297,561 bytes, sha256
//! `04f60bd8b0656b6bc5e05582dfe4dec9f3bc1c6f58363639286f31ff90207cd6`. A page
//! is the journal's, as printed at its foot.

use crate::rank::{Better, Criterion, Ranking};

/// The default ranking: return on assets, higher, at weight 2; liabilities to
/// assets, lower, at 1; the current ratio, higher, at 1; and no valuation
/// date. The screen and the as-of date are the caller's request's: the default
/// has no screen, and its as-of date is the day the list is made, as for every
/// ranking. The caller calls this, and the derivation never does.
///
/// It reads no price: each metric is placed `yes`, with no price, in
/// [`table`](crate::rank::table).
///
/// The weights: profit counts as much as safety, and the two safety measures
/// share safety's half. The structure is the paper's: "We then average these
/// three quality components to compute a single overall quality score." (page
/// 42), each component the average of its own measures (equations 3 to 6, page
/// 43). No source gives these weights for these three measures; applying the
/// paper's structure to them, and leaving growth out, is the record's own
/// reasoning. With equal weights, safety would count two thirds only because
/// it has two measures. Growth is left out because the table's growth measures
/// list apart a company with fewer years of reports in the tool.
pub fn default_composite() -> Ranking {
    Ranking {
        criteria: vec![return_on_assets(), liabilities_to_assets(), current_ratio()],
        valuation_date: None,
    }
}

/// Return on assets, higher is better, at weight 2: profit, half the score.
///
/// The paper's: it measures profitability by six measures, return on assets
/// among them, more profitable being higher quality (page 43), and "ROA is net
/// income divided by total assets IB/AT." (page 74). The record's own: the
/// tool's metric divides by the mean of the opening and closing total assets.
/// Of the paper's six, the table lets a ranking use return on assets and gross
/// margin, and gross margin is unknown for an operating filer presenting
/// neither a gross profit nor a cost of revenue, and not applicable to a bank,
/// where net income and total assets apply to every kind.
fn return_on_assets() -> Criterion {
    criterion("return_on_assets", Better::Higher, "2")
}

/// Liabilities to assets, lower is better, at weight 1: safety, a quarter of
/// the score.
///
/// The paper's: the direction. Its safety is "low leverage (LEV)" among others
/// (page 43), and "LEV is minus total debt (the sum of long-term debt,
/// short-term debt, minority interest, and preferred stock) over total assets"
/// (page 75): less owed for each dollar of assets is safer. The record's own:
/// the measure, standing in for the paper's. The tool's debt is unknown where
/// a filer's facts are silent on it, so a debt measure would list apart every
/// filer whose facts never state its borrowings. Total liabilities include
/// debt and everything else owed, so a company with no borrowings still has a
/// figure, and one that owes more than it owns reads above one, as the worst.
fn liabilities_to_assets() -> Criterion {
    criterion("liabilities_to_assets", Better::Lower, "1")
}

/// The current ratio, higher is better, at weight 1: safety, a quarter of the
/// score.
///
/// The paper's: the direction. Its safety includes "low bankruptcy risk
/// (O-Score and Z-Score)" (page 43). Its O-Score, on page 75, is minus a sum
/// in which CLCA stands at 0.076 times, so that a higher O is safer, and "CLCA
/// is current liabilities divided by current assets LCT/ACT." CLCA is the
/// current ratio turned over, so a higher current ratio is the safer side. The
/// record's own: the measure, as the plainest form of short-term safety the
/// table allows. Current assets and current liabilities apply only to an
/// operating company, so this lists apart a bank, an insurer, a REIT and an
/// investment company under `input_not_applicable`.
fn current_ratio() -> Criterion {
    criterion("current_ratio", Better::Higher, "1")
}

fn criterion(metric: &str, better: Better, weight: &str) -> Criterion {
    Criterion {
        metric: metric.into(),
        better,
        weight: weight.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use vfi_contracts::analyze_store::Premises;
    use vfi_contracts::canonical_concepts::Period;

    use super::default_composite;
    use crate::method::METHOD_VERSION;
    use crate::rank::{
        Apart, Better, Cell, Company, Criterion, Filer, Found, Order, Range, Ranking, Request, Row,
        Stored, Struck, Use, Why, rank, table,
    };
    use crate::settings::Settings;

    const RETURN_ON_ASSETS: &str = "return_on_assets";
    const LIABILITIES_TO_ASSETS: &str = "liabilities_to_assets";
    const CURRENT_RATIO: &str = "current_ratio";

    #[test]
    fn the_three_criteria_in_order_with_their_directions_and_weights_and_no_valuation_date() {
        let criterion = |metric: &str, better, weight: &str| Criterion {
            metric: metric.into(),
            better,
            weight: weight.into(),
        };
        assert_eq!(
            default_composite(),
            Ranking {
                criteria: vec![
                    criterion(RETURN_ON_ASSETS, Better::Higher, "2"),
                    criterion(LIABILITIES_TO_ASSETS, Better::Lower, "1"),
                    criterion(CURRENT_RATIO, Better::Higher, "1"),
                ],
                valuation_date: None,
            }
        );
    }

    #[test]
    fn each_criterions_metric_is_placed_yes_with_no_price_in_the_table() {
        for criterion in default_composite().criteria {
            let placed: Vec<Use> = table()
                .iter()
                .filter(|(name, _)| **name == *criterion.metric)
                .map(|(_, held)| *held)
                .collect();
            assert_eq!(
                placed,
                [Use::Ranked { range: Range::Any }],
                "{}",
                criterion.metric
            );
        }
    }

    #[test]
    fn the_preset_settings_name_the_same_eleven_settings() {
        let mut named: Vec<Box<str>> = Settings::preset()
            .used()
            .into_iter()
            .map(|setting| setting.name)
            .collect();
        named.sort();
        let mut eleven = [
            "dividend_streak_years",
            "discounted_cash_flow_discount_rate",
            "discounted_cash_flow_growth_rate",
            "discounted_cash_flow_years",
            "discounted_cash_flow_terminal_growth_rate",
            "dividend_growth_years",
            "dividend_discount_required_return",
            "dividend_discount_growth_rate",
            "dividend_discount_base_years",
            "relative_dividend_yield_years",
            "graham_aaa_bond_yield",
        ];
        eleven.sort();
        assert_eq!(named, eleven.map(Box::from));
    }

    // The record's "Worked by hand". Every company and figure is invented.

    const AS_OF: &str = "2026-12-17";
    const YEAR: (&str, &str) = ("2025-01-01", "2025-12-31");

    /// Each company in CIK order, with its return on assets, liabilities to
    /// assets and current ratio, a `!` before an absence's one reason.
    const EIGHT: [(&str, &str, &str, &str); 8] = [
        ("Oak", "0.08", "0.45", "1.3"),
        ("Pine", "0.03", "0.20", "3.5"),
        ("Quarry", "0.14", "0.72", "1.6"),
        ("Reed", "-0.04", "0.60", "0.8"),
        ("Sorrel", "0.10", "0.50", "1.1"),
        ("Tansy", "0.011", "0.91", "!input_not_applicable"),
        ("Umber", "0.025", "0.78", "!input_not_applicable"),
        ("Vetch", "0.06", "!input_unknown", "2.0"),
    ];

    /// Each place, company, score, and share per criterion in the preset's
    /// order, as analyze writes them.
    const SCORED: [(usize, &str, &str, [&str; 3]); 5] = [
        (1, "Quarry", "0.6875", ["1", "0", "0.75"]),
        (2, "Pine", "0.625", ["0.25", "1", "1"]),
        (3, "Oak", "0.5625", ["0.5", "0.75", "0.5"]),
        (3, "Sorrel", "0.5625", ["0.75", "0.5", "0.25"]),
        (5, "Reed", "0.0625", ["0", "0.25", "0"]),
    ];

    fn cik(name: &str) -> Box<str> {
        let at = EIGHT
            .iter()
            .position(|(named, ..)| *named == name)
            .expect(name);
        format!("{:010}", at + 1).into()
    }

    fn figures(name: &str) -> [&'static str; 3] {
        let (_, roa, liabilities, current) =
            EIGHT.iter().find(|(named, ..)| *named == name).expect(name);
        [roa, liabilities, current]
    }

    fn cell(metric: &str, figure: &str) -> Cell {
        Cell {
            metric: metric.into(),
            found: match figure.strip_prefix('!') {
                Some(reason) => Found::Absent {
                    reasons: vec![reason.into()],
                },
                None => Found::Value {
                    figure: figure.into(),
                    notes: Vec::new(),
                },
            },
        }
    }

    fn premises() -> Premises {
        Premises::under(
            NonZeroU32::new(METHOD_VERSION).expect("the method version is positive"),
            Settings::preset().used(),
        )
        .expect("no settings share a name")
    }

    fn eight() -> Stored {
        Stored {
            filers: EIGHT
                .iter()
                .map(|(name, ..)| Filer {
                    cik: cik(name),
                    written: "2026-12-01T09:00:00Z".into(),
                    premises: premises(),
                    valuation_date: None,
                })
                .collect(),
            rows: EIGHT
                .iter()
                .flat_map(|(name, roa, liabilities, current)| {
                    [
                        Row {
                            cik: cik(name),
                            period: Period::Duration {
                                start: YEAR.0.into(),
                                end: YEAR.1.into(),
                            },
                            cells: vec![cell(RETURN_ON_ASSETS, roa)],
                        },
                        Row {
                            cik: cik(name),
                            period: Period::Instant { at: YEAR.1.into() },
                            cells: vec![
                                cell(LIABILITIES_TO_ASSETS, liabilities),
                                cell(CURRENT_RATIO, current),
                            ],
                        },
                    ]
                })
                .collect(),
        }
    }

    fn company(name: &str) -> Company {
        Company {
            cik: cik(name),
            year: Period::Duration {
                start: YEAR.0.into(),
                end: YEAR.1.into(),
            },
            passed_over: Vec::new(),
        }
    }

    fn ranked() -> crate::rank::Answer {
        rank(
            &eight(),
            &Request {
                as_of: AS_OF.into(),
                premises: premises(),
                screen: Vec::new(),
                ranking: Some(default_composite()),
            },
        )
        .expect("the preset is no refusal")
    }

    /// A company's place, the company, its score, and each criterion's
    /// metric, figure and share.
    type Place<'a> = (usize, Company, &'a str, Vec<(&'a str, &'a str, &'a str)>);

    #[test]
    fn the_invented_eight_give_the_records_places_scores_and_shares() {
        let answer = ranked();
        let Order::Scored(scored) = &answer.order else {
            panic!("not a ranking's order: {:?}", answer.order);
        };
        let got: Vec<Place> = scored
            .iter()
            .map(|scored| {
                (
                    scored.place,
                    scored.company.clone(),
                    &*scored.score,
                    scored
                        .criteria
                        .iter()
                        .map(|placed| (&*placed.metric, &*placed.figure, &*placed.share))
                        .collect(),
                )
            })
            .collect();
        let expected: Vec<Place> = SCORED
            .iter()
            .map(|(place, name, score, shares)| {
                (
                    *place,
                    company(name),
                    *score,
                    [RETURN_ON_ASSETS, LIABILITIES_TO_ASSETS, CURRENT_RATIO]
                        .into_iter()
                        .zip(figures(name))
                        .zip(*shares)
                        .map(|((metric, figure), share)| (metric, figure, share))
                        .collect(),
                )
            })
            .collect();
        assert_eq!(got, expected);
        assert_eq!(answer.made.scored, SCORED.len());
        assert!(
            cik("Oak") < cik("Sorrel"),
            "a shared place is listed by CIK"
        );
    }

    #[test]
    fn tansy_umber_and_vetch_are_listed_apart_each_with_its_reason() {
        let struck = |metric: &str, reason: &str| Why::Struck {
            metric: metric.into(),
            struck: Struck::Absent {
                reasons: vec![reason.into()],
            },
        };
        let apart = |name: &str, why: Why| Apart {
            cik: cik(name),
            read: Some(company(name)),
            reasons: vec![why],
        };
        let answer = ranked();
        assert_eq!(
            answer.apart,
            [
                apart("Tansy", struck(CURRENT_RATIO, "input_not_applicable")),
                apart("Umber", struck(CURRENT_RATIO, "input_not_applicable")),
                apart("Vetch", struck(LIABILITIES_TO_ASSETS, "input_unknown")),
            ]
        );
        assert!(answer.screened_out.is_empty());
    }
}
