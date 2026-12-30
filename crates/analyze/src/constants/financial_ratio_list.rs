//! The CFA Institute's published list of financial ratios, named once, by
//! item, for the comments that point to it and for the source a reader is
//! shown.
//!
//! The copy is 2 pages, 192,138 bytes, sha256
//! `e566001f58129891d37c22e71a3ead7df5c40da764c8809e764a7545f3da0f5e`. It
//! states definitions, and says nothing of how a figure is read. Its preface:
//! "Candidates should be aware that certain ratios may be defined
//! differently." And: "when alternative ratio definitions exist and no
//! specific definition is given in the question, candidates should use the
//! definition provided in this list of ratios."
//!
//! Beside an item stands the origin the accepted record of the metric names,
//! which no run has opened. No record names one for the current ratio or for
//! debt to equity, and their items stand alone. An item is quoted where it is read, as printed,
//! a line's break taken as a space.

/// The origin `docs/adr/which-other-period-a-metric-reads.md` and
/// `docs/adr/common-shareholder-forms.md` name.
macro_rules! financial_analysis_techniques {
    () => {
        concat!(
            "Robinson, T. R., Henry, E., Pirie, W. L., and Broihahn, M. A., International ",
            "Financial Statement Analysis, 3rd ed., CFA Institute Investment Series, Wiley, 2015, ",
            "the chapter \"Financial Analysis Techniques\"",
        )
    };
}

/// The origin `docs/adr/common-shareholder-forms.md` names beside it for
/// retention and sustainable growth.
macro_rules! discounted_dividend_valuation {
    () => {
        concat!(
            "Pinto, J. E., Henry, E., Robinson, T. R., and Stowe, J. D., Equity Asset Valuation, ",
            "3rd ed., CFA Institute Investment Series, Wiley, 2015, the chapter \"Discounted ",
            "Dividend Valuation\"",
        )
    };
}

/// Where an item of the list stands.
macro_rules! listed {
    ($item:literal) => {
        concat!(
            "CFA Institute, CFA Program Level II Financial Ratio List, item ",
            $item,
            ", read on 2026-12-30 at ",
            "https://www.cfainstitute.org/sites/default/files/-/media/documents/support/programs/",
            "cfa/cfa_program_level_ii_financial_ratio_list.pdf",
        )
    };
}

/// Where an item of the list stands, and the origin beside it.
macro_rules! cited {
    ($item:literal, $($origin:expr),+) => {
        concat!(
            listed!($item),
            "; the origin, ",
            $($origin,)+
            ", not read from the workspace",
        )
    };
}

/// Where the list states the current ratio.
pub(crate) const CURRENT_RATIO_CITED: &str = listed!("1");

/// Where the list states the total asset turnover ratio.
pub(crate) const ASSET_TURNOVER_CITED: &str = cited!("14", financial_analysis_techniques!());

/// Where the list states the return on assets.
pub(crate) const RETURN_ON_ASSETS_CITED: &str = cited!("20", financial_analysis_techniques!());

/// Where the list states the return on equity.
pub(crate) const RETURN_ON_EQUITY_CITED: &str = cited!("21", financial_analysis_techniques!());

/// Where the list states the return on common equity.
pub(crate) const RETURN_ON_COMMON_EQUITY_CITED: &str =
    cited!("24", financial_analysis_techniques!());

/// Where the list states the debt-to-equity ratio.
pub(crate) const DEBT_TO_EQUITY_CITED: &str = listed!("31");

/// Where the list states the dividend payout ratio. The origins are the ones
/// the accepted record names for the retention rate, which is one less it.
pub(crate) const DIVIDEND_PAYOUT_RATIO_CITED: &str = cited!(
    "35",
    financial_analysis_techniques!(),
    ", not read from the workspace; and ",
    discounted_dividend_valuation!()
);

/// Where the list states the retention rate.
pub(crate) const RETENTION_RATE_CITED: &str = cited!(
    "36",
    financial_analysis_techniques!(),
    ", not read from the workspace; and ",
    discounted_dividend_valuation!()
);

/// Where the list states the sustainable growth rate.
pub(crate) const SUSTAINABLE_GROWTH_RATE_CITED: &str = cited!(
    "37",
    financial_analysis_techniques!(),
    ", not read from the workspace; and ",
    discounted_dividend_valuation!()
);
