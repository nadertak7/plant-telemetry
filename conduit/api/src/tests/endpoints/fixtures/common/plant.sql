INSERT INTO
    plant
    (id, display_name, lower_threshold_perc, warning_threshold_perc, upper_threshold_perc, archived_at)
VALUES
    (1, 'Active Plant', 30, 40, 50, NULL),
    (2, 'Archived Plant', 30, 40, 50, '1970-01-01'),
    (3, 'Active Plant (with telemetry)', 50, 60, 70, NULL),
    (4, 'Archived Plant (with telemetry)', 30, 40, 50, '1970-01-01')
