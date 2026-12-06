//! Parameter paginasi `?page=1&pageSize=20` (maks 100).

use serde::Deserialize;

use super::PageMeta;

pub const DEFAULT_PAGE_SIZE: u32 = 20;
pub const MAX_PAGE_SIZE: u32 = 100;

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageParams {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl PageParams {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }

    pub fn page_size(&self) -> u32 {
        self.page_size
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE)
    }

    pub fn offset(&self) -> u64 {
        u64::from(self.page() - 1) * u64::from(self.page_size())
    }

    pub fn meta(&self, total: i64) -> PageMeta {
        PageMeta {
            page: self.page(),
            page_size: self.page_size(),
            total: total.max(0) as u64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_clamping() {
        let p = PageParams::default();
        assert_eq!((p.page(), p.page_size(), p.offset()), (1, 20, 0));
        let p = PageParams {
            page: Some(3),
            page_size: Some(500),
        };
        assert_eq!((p.page(), p.page_size(), p.offset()), (3, 100, 200));
        let p = PageParams {
            page: Some(0),
            page_size: Some(0),
        };
        assert_eq!((p.page(), p.page_size()), (1, 1));
    }
}
