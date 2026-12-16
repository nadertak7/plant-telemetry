use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use serde::{self, Deserialize};

use crate::error::plant_telemetry::PlantTelemetryReadError;
use crate::schema::common::SortOrder;

pub struct PlantTelemetryRecord {
    pub id: i32,
    pub adc: i32,
    pub moisture_perc: f64,
    pub recorded_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub sensor_id: i32,
    pub sensor_topic: String,
}

#[derive(Serialize, Clone)]
pub struct PlantTelemetryPlant {
    pub id: i32,
    pub display_name: String,
}

#[derive(Serialize)]
pub struct PlantTelemetrySensor {
    id: i32,
    topic: String,
}

#[derive(Serialize)]
pub struct PlantTelemetryRead {
    id: i32,
    adc: i32,
    moisture_perc: f64,
    recorded_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    plant: PlantTelemetryPlant,
    sensor: PlantTelemetrySensor,
}

impl From<(PlantTelemetryRecord, PlantTelemetryPlant)> for PlantTelemetryRead {
    fn from((row, plant): (PlantTelemetryRecord, PlantTelemetryPlant)) -> Self {
        Self {
            id: row.id,
            adc: row.adc,
            moisture_perc: row.moisture_perc,
            recorded_at: row.recorded_at,
            created_at: row.created_at,
            plant: PlantTelemetryPlant {
                id: plant.id,
                display_name: plant.display_name,
            },
            sensor: PlantTelemetrySensor {
                id: row.sensor_id,
                topic: row.sensor_topic,
            },
        }
    }
}

#[derive(Deserialize)]
pub struct PlantTelemetryReadParams {
    #[serde(default)]
    order_by: SortOrder,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
}

pub struct PlantTelemetryReadParamsValidated {
    pub order_by: SortOrder,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

impl TryFrom<PlantTelemetryReadParams> for PlantTelemetryReadParamsValidated {
    type Error = PlantTelemetryReadError;

    fn try_from(value: PlantTelemetryReadParams) -> Result<Self, Self::Error> {
        let now = Utc::now();
        let from = match value.from {
            Some(from) => from,
            None => now - TimeDelta::days(3),
        };
        let to = match value.to {
            Some(to) => to,
            None => now,
        };

        if from > to {
            return Err(PlantTelemetryReadError::InvalidDateOrder { from, to });
        }
        if to - from > TimeDelta::days(5) {
            return Err(PlantTelemetryReadError::InvalidDateRange { from, to });
        };

        Ok(Self {
            order_by: value.order_by,
            from,
            to,
        })
    }
}
