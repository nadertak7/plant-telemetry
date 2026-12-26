INSERT INTO
    plant_telemetry
    (id, plant_id, sensor_id, adc, moisture_perc, recorded_at)
VALUES
    -- Records for the same plant, one later than the other
    (1, 3, 1, 500, 50, '1970-01-01'),
    (2, 3, 1, 1000, 100, '1970-01-02'),
    -- Records for an archived plant
    (3, 4, 2, 1000, 100, '1970-01-03')
