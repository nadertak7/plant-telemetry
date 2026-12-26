-- Complete database for the plant_telemetry test suite.
INSERT INTO
    plant
    (id, display_name, lower_threshold_perc, warning_threshold_perc, upper_threshold_perc, archived_at)
VALUES
    (1, 'Plant', 30, 40, 50, NULL);

INSERT INTO
    sensor
    (id, topic, plant_id, dry_adc, wet_adc, archived_at)
VALUES
    (1, 'sensor/1', 1, 1000, 0, NULL);

INSERT INTO
    plant_telemetry
    (id, plant_id, sensor_id, adc, moisture_perc, recorded_at)
VALUES
    (4, 1, 1, 500, 50, '1970-01-03'),
    (5, 1, 1, 550, 55, '1970-01-04'),
    (6, 1, 1, 530, 53, '1970-01-05'),
    (7, 1, 1, 510, 53, '1970-01-06'),
    (8, 1, 1, 300, 30, NOW() - INTERVAL '6 DAY'),
    (9, 1, 1, 400, 40, NOW() - INTERVAL '2.9 DAY'),
    (10, 1, 1, 350, 35, NOW() - INTERVAL '1 DAY'),
    (11, 1, 1, 340, 34, NOW()),
    (12, 1, 1, 340, 34, NOW() - INTERVAL '4 DAY');
