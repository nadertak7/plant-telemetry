#!/bin/sh
set -eu

POSTGRES_APPUSER_USERNAME=$(cat "/run/secrets/postgres_appuser_username")

pg_isready -U "${POSTGRES_APPUSER_USERNAME}" --dbname plant_telemetry
