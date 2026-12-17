//! Which hosts a fetch may reach. Only that: how a request gets to one is the
//! chokepoint's business, and this file has no way to send anything.

/// Every host the fetch stage may contact.
///
/// This is the list, and it is the only one. A second copy anywhere would be a
/// second answer to "may we reach this", and the copy that drifts is the one
/// nobody reads.
///
/// Entries are whole host names, matched entire. Not suffixes: a rule that
/// allowed anything ending in `sec.gov` would allow `sec.gov.example.com`,
/// which belongs to whoever registered `example.com`.
///
/// Each entry names the source the host belongs to, because being listed is not
/// enough to be sent to: a request reaches a host only under that source's own
/// header and pace.
pub const ALLOWED_HOSTS: &[(&str, Upstream)] = &[
    // EDGAR itself: the filing archives, and the browse and search endpoints.
    ("www.sec.gov", Upstream::Edgar),
    // EDGAR's JSON: company submissions, company facts, and the frames.
    ("data.sec.gov", Upstream::Edgar),
    // Tiingo's end-of-day prices.
    (TIINGO_HOST, Upstream::Tiingo),
    // Tiingo's published files: the list of every ticker it prices.
    (TIINGO_MEDIA_HOST, Upstream::TiingoMedia),
];

/// The host Tiingo's prices come from, and the one its spent record is opened
/// for.
pub const TIINGO_HOST: &str = "api.tiingo.com";

/// The host Tiingo's ticker list is published on.
pub(crate) const TIINGO_MEDIA_HOST: &str = "apimedia.tiingo.com";

/// Whose a listed host is. Not [`crate::Source`], which is the one request a
/// record came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Upstream {
    /// The SEC's filings, asked under the user's declaration.
    Edgar,
    /// Market prices, asked under the user's key.
    Tiingo,
    /// Files the price source publishes for anyone, asked naming nobody.
    TiingoMedia,
}

/// The source `host` belongs to, or `None` where the list does not allow it.
///
/// ASCII case-insensitive, because DNS is: `WWW.SEC.GOV` names the same host as
/// the entry above, and a comparison that missed that would withhold a host the
/// list allows — the safe direction to be wrong in, and still wrong.
pub(crate) fn source_of(host: &str) -> Option<Upstream> {
    ALLOWED_HOSTS
        .iter()
        .find(|(allowed, _)| allowed.eq_ignore_ascii_case(host))
        .map(|(_, source)| *source)
}

#[cfg(test)]
mod tests {
    use super::{ALLOWED_HOSTS, source_of};

    #[test]
    fn every_listed_host_is_allowed() {
        assert!(!ALLOWED_HOSTS.is_empty(), "the list allows nothing at all");
        for (host, source) in ALLOWED_HOSTS {
            assert_eq!(
                source_of(host),
                Some(*source),
                "{host} is on the list and is not allowed"
            );
        }
    }

    #[test]
    fn case_is_not_what_makes_a_host_a_different_host() {
        for (host, source) in ALLOWED_HOSTS {
            assert_eq!(
                source_of(&host.to_uppercase()),
                Some(*source),
                "{host} shouted is the same host"
            );
        }
    }

    #[test]
    fn a_host_the_list_does_not_name_is_not_allowed() {
        assert_eq!(source_of("filings.example.com"), None);
        assert_eq!(source_of(""), None);
    }

    /// The two shapes a suffix rule and a prefix rule would each wave through.
    /// Neither is the listed host; both are one registration away from being
    /// somebody else's.
    #[test]
    fn a_host_that_merely_contains_a_listed_one_is_not_allowed() {
        for (host, _) in ALLOWED_HOSTS {
            assert_eq!(source_of(&format!("{host}.example.com")), None);
            assert_eq!(source_of(&format!("example-{host}")), None);
        }
    }
}
