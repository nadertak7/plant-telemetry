DO
$do$

DECLARE
    appuser_username TEXT := CURRENT_SETTING('db_init.appuser_username');
    appuser_password TEXT := CURRENT_SETTING('db_init.appuser_password');

BEGIN
    IF EXISTS (
        SELECT FROM pg_roles
        WHERE  rolname = 'appuser_group'
    )
    THEN
        RAISE NOTICE 'Role "appuser_group" already exists. Skipping.';
    ELSE
        CREATE ROLE
            appuser_group;
    END IF;

    GRANT CONNECT ON DATABASE plant_telemetry
        TO appuser_group;
    GRANT USAGE ON SCHEMA public
        TO appuser_group;
    GRANT USAGE ON ALL SEQUENCES IN SCHEMA public
        TO appuser_group;
    GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public
        TO appuser_group;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES
        TO appuser_group;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE ON SEQUENCES
        TO appuser_group;

    IF EXISTS (
        SELECT FROM pg_roles
        WHERE rolname = appuser_username
     )
     THEN
        RAISE NOTICE 'Role "appuser" already exists. Skipping.';
    ELSE
        EXECUTE FORMAT('CREATE ROLE %I', appuser_username);
    END IF;

    EXECUTE FORMAT('ALTER ROLE %I WITH LOGIN PASSWORD %L',
        appuser_username,
        appuser_password
    );
    EXECUTE FORMAT(
        'GRANT appuser_group TO %I',
        appuser_username
    );

END
$do$;
