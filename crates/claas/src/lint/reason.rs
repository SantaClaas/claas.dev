//! Why a project departs from a rule or a shared setting. Expectations in Rust code and entries in
//! Cargo's metadata both give one, and both count only a reason that says something: a blank one
//! is the same as none.

/// A reason that isn't blank. Only [`Reason::try_from`] makes one, so holding one proves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reason(String);

impl TryFrom<&str> for Reason {
    type Error = ();

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        if text.trim().is_empty() {
            return Err(());
        }

        Ok(Self(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_a_reason_that_says_something() {
        assert!(Reason::try_from("A constant calls it.").is_ok());
    }

    #[test]
    fn refuses_a_blank_reason() {
        assert_eq!(Reason::try_from(""), Err(()));
        assert_eq!(Reason::try_from("  \n"), Err(()));
    }
}
