use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(sqlx::FromRow)]
pub struct PlantRecord {
    pub id: i32,
    pub display_name: String,
    pub lower_threshold_perc: f64,
    pub warning_threshold_perc: f64,
    pub upper_threshold_perc: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub last_reading_recorded_at: Option<DateTime<Utc>>,
    pub last_reading_adc: Option<i32>,
    pub last_reading_moisture_perc: Option<f64>,
}

#[derive(Serialize, Debug, Eq, PartialEq)]
pub enum PlantMoistureStatus {
    Over,
    Optimal,
    Warning,
    Critical,
}

impl PlantMoistureStatus {
    pub fn from_moisture_perc(
        moisture_perc: f64,
        upper_threshold: f64,
        warning_threshold: f64,
        lower_threshold: f64,
    ) -> Self {
        if moisture_perc >= upper_threshold {
            Self::Over
        } else if moisture_perc <= lower_threshold {
            Self::Critical
        } else if moisture_perc <= warning_threshold {
            Self::Warning
        } else {
            Self::Optimal
        }
    }
}

#[derive(Serialize)]
pub struct PlantLastReading {
    recorded_at: DateTime<Utc>,
    adc: i32,
    moisture_perc: f64,
    status: PlantMoistureStatus,
}

#[derive(Serialize)]
pub struct PlantRead {
    pub id: i32,
    pub display_name: String,
    pub lower_threshold_perc: f64,
    pub warning_threshold_perc: f64,
    pub upper_threshold_perc: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub last_reading: Option<PlantLastReading>,
}

impl From<PlantRecord> for PlantRead {
    fn from(row: PlantRecord) -> Self {
        let last_reading = if let (Some(recorded_at), Some(adc), Some(moisture_perc)) = (
            row.last_reading_recorded_at,
            row.last_reading_adc,
            row.last_reading_moisture_perc,
        ) {
            Some(PlantLastReading {
                recorded_at,
                adc,
                moisture_perc,
                status: PlantMoistureStatus::from_moisture_perc(
                    moisture_perc,
                    row.upper_threshold_perc,
                    row.warning_threshold_perc,
                    row.lower_threshold_perc,
                ),
            })
        } else {
            None
        };

        PlantRead {
            id: row.id,
            display_name: row.display_name,
            lower_threshold_perc: row.lower_threshold_perc,
            warning_threshold_perc: row.warning_threshold_perc,
            upper_threshold_perc: row.upper_threshold_perc,
            created_at: row.created_at,
            updated_at: row.updated_at,
            archived_at: row.archived_at,
            last_reading,
        }
    }
}

#[derive(Deserialize)]
pub struct PlantListParameters {
    pub name: Option<String>,
    pub archived: Option<bool>,
}

#[derive(Deserialize)]
pub struct PlantCreate {
    pub display_name: String,
    pub lower_threshold_perc: f64,
    pub warning_threshold_perc: f64,
    pub upper_threshold_perc: f64,
}

#[derive(Deserialize)]
pub struct PlantUpdate {
    pub display_name: String,
    pub lower_threshold_perc: f64,
    pub warning_threshold_perc: f64,
    pub upper_threshold_perc: f64,
    #[serde(default)]
    pub archived: bool,
}
