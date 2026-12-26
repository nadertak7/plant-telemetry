use crate::schema::plant::PlantMoistureStatus;
use rstest::rstest;

#[rstest]
#[case::over(80.0, PlantMoistureStatus::Over)]
#[case::over_eq(70.0, PlantMoistureStatus::Over)]
#[case::warning(40.0, PlantMoistureStatus::Warning)]
#[case::warning_eq(50.0, PlantMoistureStatus::Warning)]
#[case::critical(20.0, PlantMoistureStatus::Critical)]
#[case::critical_eq(30.0, PlantMoistureStatus::Critical)]
#[case::optimal(60.0, PlantMoistureStatus::Optimal)]
fn test_moisture_status_calculations(
    #[case] input_moisture_perc: f64,
    #[case] expected_status: PlantMoistureStatus,
) {
    let actual_status =
        PlantMoistureStatus::from_moisture_perc(input_moisture_perc, 70.0, 50.0, 30.0);
    assert_eq!(actual_status, expected_status)
}
