use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Puzzle {
    pub id: i64,
    pub day: u8,
    pub input: String,
    pub part_one: Option<String>,
    pub part_two: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
