#!/bin/sh
set -eu

POSTGRES_SUPER_USERNAME=$(cat "/run/secrets/postgres_super_username")

pg_isready -U "${POSTGRES_SUPER_USERNAME}" --dbname plant_telemetry
