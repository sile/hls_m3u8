#[cfg(not(feature = "time"))]
use std::borrow::Cow;
use std::convert::TryFrom;
use std::fmt;
use std::marker::PhantomData;

#[cfg(feature = "time")]
use time::OffsetDateTime;

/// RFC 3339 with exactly millisecond precision and an explicit `Z` for UTC.
#[cfg(feature = "time")]
const RFC3339_MILLIS_Z: &[time::format_description::BorrowedFormatItem<'static>] =
    time::macros::format_description!(
        "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z"
    );

/// RFC 3339 with exactly millisecond precision and an explicit UTC offset.
#[cfg(feature = "time")]
const RFC3339_MILLIS_OFFSET: &[time::format_description::BorrowedFormatItem<'static>] =
    time::macros::format_description!(
        "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3][offset_hour sign:mandatory]:[offset_minute]"
    );

/// Formats an [`OffsetDateTime`] as RFC 3339 with exactly millisecond
/// precision, preserving the original UTC offset and using `Z` for UTC.
#[cfg(feature = "time")]
fn format_rfc3339_millis(date_time: OffsetDateTime) -> String {
    let format = if date_time.offset() == time::UtcOffset::UTC {
        RFC3339_MILLIS_Z
    } else {
        RFC3339_MILLIS_OFFSET
    };
    date_time
        .format(format)
        .expect("the format description is valid and can not fail")
}

use crate::types::ProtocolVersion;
use crate::utils::tag;
use crate::{Error, RequiredVersion};

/// Associates the first sample of a [`MediaSegment`] with an absolute date
/// and/or time.
///
/// ## Features
///
/// By enabling the `time` feature the `date_time`-field will change from
/// `String` to `OffsetDateTime` and the traits
/// - `Deref<Target=OffsetDateTime>`,
/// - `DerefMut<Target=OffsetDateTime>`
/// - and `Copy`
///
/// will be derived.
///
/// [`MediaSegment`]: crate::MediaSegment
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "time", derive(Copy))]
#[non_exhaustive]
pub struct ExtXProgramDateTime<'a> {
    /// The date-time of the first sample of the associated media segment.
    #[cfg(feature = "time")]
    pub date_time: OffsetDateTime,
    /// The date-time of the first sample of the associated media segment.
    #[cfg(not(feature = "time"))]
    pub date_time: Cow<'a, str>,
    _p: PhantomData<&'a str>,
}

#[cfg(feature = "time")]
impl core::ops::Deref for ExtXProgramDateTime<'_> {
    type Target = OffsetDateTime;

    fn deref(&self) -> &Self::Target {
        &self.date_time
    }
}

#[cfg(feature = "time")]
impl core::ops::DerefMut for ExtXProgramDateTime<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.date_time
    }
}

impl<'a> ExtXProgramDateTime<'a> {
    pub(crate) const PREFIX: &'static str = "#EXT-X-PROGRAM-DATE-TIME:";

    /// Makes a new [`ExtXProgramDateTime`] tag.
    ///
    /// # Example
    ///
    /// ```
    /// # use hls_m3u8::tags::ExtXProgramDateTime;
    /// use time::macros::datetime;
    ///
    /// let program_date_time = ExtXProgramDateTime::new(
    ///     datetime!(2010-02-19 14:54:23.031 +08:00),
    /// );
    /// ```
    #[must_use]
    #[cfg(feature = "time")]
    pub const fn new(date_time: OffsetDateTime) -> Self {
        Self {
            date_time,
            _p: PhantomData,
        }
    }

    /// Makes a new [`ExtXProgramDateTime`] tag.
    ///
    /// # Example
    ///
    /// ```
    /// # use hls_m3u8::tags::ExtXProgramDateTime;
    /// let program_date_time = ExtXProgramDateTime::new("2010-02-19T14:54:23.031+08:00");
    /// ```
    #[cfg(not(feature = "time"))]
    pub fn new<T: Into<Cow<'a, str>>>(date_time: T) -> Self {
        Self {
            date_time: date_time.into(),
            _p: PhantomData,
        }
    }

    /// Makes the struct independent of its lifetime, by taking ownership of all
    /// internal [`Cow`]s.
    ///
    /// # Note
    ///
    /// This is a relatively expensive operation.
    #[must_use]
    pub fn into_owned(self) -> ExtXProgramDateTime<'static> {
        ExtXProgramDateTime {
            #[cfg(not(feature = "time"))]
            date_time: Cow::Owned(self.date_time.into_owned()),
            #[cfg(feature = "time")]
            date_time: self.date_time,
            _p: PhantomData,
        }
    }
}

/// This tag requires [`ProtocolVersion::V1`].
impl RequiredVersion for ExtXProgramDateTime<'_> {
    fn required_version(&self) -> ProtocolVersion {
        ProtocolVersion::V1
    }
}

impl fmt::Display for ExtXProgramDateTime<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date_time = {
            #[cfg(feature = "time")]
            {
                format_rfc3339_millis(self.date_time)
            }
            #[cfg(not(feature = "time"))]
            {
                self.date_time.as_ref().to_owned()
            }
        };
        write!(f, "{}{}", Self::PREFIX, date_time)
    }
}

impl<'a> TryFrom<&'a str> for ExtXProgramDateTime<'a> {
    type Error = Error;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        let input = tag(input, Self::PREFIX)?;

        Ok(Self::new({
            #[cfg(feature = "time")]
            {
                OffsetDateTime::parse(input, &time::format_description::well_known::Rfc3339)
                    .map_err(Error::time)?
            }
            #[cfg(not(feature = "time"))]
            {
                input
            }
        }))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[cfg(feature = "time")]
    use core::ops::DerefMut;
    #[cfg(feature = "time")]
    use time::Month;

    #[cfg(feature = "time")]
    fn example_date_time() -> OffsetDateTime {
        time::macros::datetime!(2010-02-19 14:54:23.031 +08:00)
    }

    #[test]
    fn test_display() {
        assert_eq!(
            ExtXProgramDateTime::new({
                #[cfg(feature = "time")]
                {
                    example_date_time()
                }
                #[cfg(not(feature = "time"))]
                {
                    "2010-02-19T14:54:23.031+08:00"
                }
            })
            .to_string(),
            "#EXT-X-PROGRAM-DATE-TIME:2010-02-19T14:54:23.031+08:00".to_string()
        );
    }

    #[test]
    fn test_parser() {
        assert_eq!(
            ExtXProgramDateTime::new({
                #[cfg(feature = "time")]
                {
                    example_date_time()
                }
                #[cfg(not(feature = "time"))]
                {
                    "2010-02-19T14:54:23.031+08:00"
                }
            }),
            ExtXProgramDateTime::try_from("#EXT-X-PROGRAM-DATE-TIME:2010-02-19T14:54:23.031+08:00")
                .unwrap()
        );
    }

    #[test]
    fn test_required_version() {
        assert_eq!(
            ExtXProgramDateTime::new({
                #[cfg(feature = "time")]
                {
                    example_date_time()
                }
                #[cfg(not(feature = "time"))]
                {
                    "2010-02-19T14:54:23.031+08:00"
                }
            })
            .required_version(),
            ProtocolVersion::V1
        );
    }

    #[test]
    #[cfg(feature = "time")]
    fn test_deref() {
        assert_eq!(ExtXProgramDateTime::new(example_date_time()).year(), 2010);
        assert_eq!(
            ExtXProgramDateTime::new(example_date_time()).month(),
            Month::February
        );
    }

    #[test]
    #[cfg(feature = "time")]
    fn test_deref_mut() {
        assert_eq!(
            ExtXProgramDateTime::new(example_date_time()).deref_mut(),
            &mut example_date_time(),
        );
    }
}
