use serde::Deserialize;

#[derive(Deserialize)]
pub struct ObjectWithId {
    pub id: i32,
}

#[derive(Deserialize, Default)]
pub enum SortOrder {
    Ascending,
    #[default]
    Descending,
}

impl SortOrder {
    pub fn repr(&self) -> &str {
        match self {
            SortOrder::Ascending => "ASC",
            SortOrder::Descending => "DESC",
        }
    }
}
