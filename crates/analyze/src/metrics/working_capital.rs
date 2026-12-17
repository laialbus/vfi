//! Working capital, formed once, here: current assets less current
//! liabilities, at one instant. Every metric that reads it reads it from this
//! module, and none writes the subtraction itself:
//! `altman_working_capital_to_total_assets` and `altman_z_score`, both through
//! [`super::altman`], and `graham_working_capital_buying_point` and
//! `price_to_graham_working_capital_buying_point`, both through
//! [`super::graham_working_capital_buying_point`]. What it is is
//! `docs/adr/altman-z-score.md`'s, under the method version; that Graham's
//! rule reads it, and no other liability beside it, is
//! `docs/adr/graham-simple-criteria.md`'s.
//!
//! It is no metric of the method and is handed over nowhere: it has no
//! catalogue entry, and no name crosses `analyze-store` for it.
//! `docs/adr/canonical-concepts.md` lists it among the derived values, of
//! which "Each is a combination of concepts above and belongs to analysis."
//! Each reader makes both reads, and the term's reasons are theirs: no outcome
//! says the term was absent.

use crate::arithmetic::Number;

/// Working capital: current assets less current liabilities, both at one
/// instant. It gives a number with its sign and asks no condition: a negative
/// working capital is a value of the term. Neither input contributes nothing
/// where it is absent.
///
/// Source: Altman, E. I., "Predicting Financial Distress of Companies:
/// Revisiting the Z-Score and ZETA® Models", July 2000, cited in full at
/// [`super::altman`], page 10: "Working capital is defined as the difference
/// between current assets and current liabilities."
pub(super) fn working_capital(current_assets: &Number, current_liabilities: &Number) -> Number {
    current_assets.minus(current_liabilities)
}

#[cfg(test)]
mod tests {
    use super::working_capital;
    use crate::arithmetic::Number;
    use crate::metrics::DERIVATIONS;

    #[test]
    fn working_capital_is_current_assets_less_current_liabilities_with_its_sign() {
        let number = |amount| Number::read(amount).expect("a decimal");
        for (current_assets, difference) in [("400", "150"), ("250", "0"), ("200", "-50")] {
            assert_eq!(
                working_capital(&number(current_assets), &number("250")),
                number(difference),
                "{current_assets} less 250"
            );
        }
    }

    #[test]
    fn no_entry_is_named_for_working_capital_and_three_names_hold_its_characters() {
        let holding: Vec<&str> = DERIVATIONS
            .iter()
            .map(|derivation| derivation.entry.name)
            .filter(|name| name.contains("working_capital"))
            .collect();
        assert_eq!(
            holding,
            [
                "altman_working_capital_to_total_assets",
                "graham_working_capital_buying_point",
                "price_to_graham_working_capital_buying_point"
            ]
        );
    }
}
