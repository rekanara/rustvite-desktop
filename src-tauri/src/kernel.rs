//! Small helpers every feature shares: ids, timestamps and paging.

use serde::{Deserialize, Serialize};
use specta::Type;
use time::{OffsetDateTime, format_description::BorrowedFormatItem, macros::format_description};

pub const MAX_PAGE_SIZE: u32 = 100;

const TIMESTAMP: &[BorrowedFormatItem<'_>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z");
const FILE_STAMP: &[BorrowedFormatItem<'_>] =
    format_description!("[year][month][day]-[hour][minute][second]");

/// A time-ordered id, safe to generate on several devices.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

fn format(at: OffsetDateTime, items: &[BorrowedFormatItem<'_>]) -> String {
    // Only fails for formats that need data a full date-time does not have.
    at.format(items).unwrap_or_default()
}

/// Now, in the one timestamp format the database uses.
pub fn now() -> String {
    timestamp(OffsetDateTime::now_utc())
}

pub fn timestamp(at: OffsetDateTime) -> String {
    format(at, TIMESTAMP)
}

/// Compact time for file names.
pub fn file_stamp() -> String {
    // Local time, since people read it. Linux refuses the offset once threads run: UTC then.
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    format(now, FILE_STAMP)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SortOrder {
    Asc,
    #[default]
    Desc,
}

#[derive(Debug, Clone, Copy, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageRequest {
    pub page: u32,
    pub limit: u32,
}

impl PageRequest {
    /// Clamps to sane bounds instead of trusting the caller.
    pub fn limit(self) -> u32 {
        self.limit.clamp(1, MAX_PAGE_SIZE)
    }

    pub fn page(self) -> u32 {
        self.page.max(1)
    }

    pub fn offset(self) -> i64 {
        i64::from(self.page() - 1) * i64::from(self.limit())
    }
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    pub total: u32,
    pub page: u32,
    pub limit: u32,
    pub total_pages: u32,
}

#[derive(Debug, Serialize, Type)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub meta: PageMeta,
}

impl<T> Page<T> {
    pub fn new(data: Vec<T>, total: i64, request: PageRequest) -> Self {
        let total = u32::try_from(total).unwrap_or(u32::MAX);
        Self {
            data,
            meta: PageMeta {
                total,
                page: request.page(),
                limit: request.limit(),
                total_pages: total.div_ceil(request.limit()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_have_a_fixed_width_so_text_order_is_time_order() {
        let t = timestamp(OffsetDateTime::UNIX_EPOCH);
        assert_eq!(t, "1970-01-01T00:00:00.000Z");
        assert_eq!(now().len(), t.len());
    }

    #[test]
    fn paging_is_clamped() {
        let r = PageRequest { page: 0, limit: 0 };
        assert_eq!((r.page(), r.limit(), r.offset()), (1, 1, 0));
        let r = PageRequest {
            page: u32::MAX,
            limit: u32::MAX,
        };
        assert_eq!(r.limit(), MAX_PAGE_SIZE);
        assert!(r.offset() > 0);
        assert_eq!(
            Page::<()>::new(vec![], 101, PageRequest { page: 1, limit: 20 })
                .meta
                .total_pages,
            6
        );
    }
}
