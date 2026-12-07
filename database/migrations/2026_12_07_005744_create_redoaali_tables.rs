use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE permission_levels (
            id smallint PRIMARY KEY,
            name text NOT NULL UNIQUE
        );
        INSERT INTO permission_levels VALUES (1, 'Administrador'), (2, 'Doador'), (3, 'Beneficiário');
        ALTER TABLE users RENAME COLUMN name TO business_name;
        ALTER TABLE users
            ADD COLUMN representative_name text NOT NULL,
            ADD COLUMN cnpj varchar(14) UNIQUE CHECK (cnpj ~ '^[0-9]{{14}}$'),
            ADD COLUMN permission_access smallint NOT NULL REFERENCES permission_levels,
            ADD COLUMN status boolean NOT NULL DEFAULT false,
            ADD CHECK (permission_access = 1 OR cnpj IS NOT NULL);
        CREATE TABLE telefones (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            userowner_id bigint NOT NULL REFERENCES users ON DELETE CASCADE,
            tipo text NOT NULL CHECK (tipo IN ('telefone', 'celular')),
            numero varchar(11) NOT NULL CHECK (numero ~ '^[0-9]{{10,11}}$'),
            UNIQUE (userowner_id, tipo)
        );
        CREATE TABLE enderecos (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            userowner_id bigint NOT NULL REFERENCES users,
            name_place varchar(60) NOT NULL,
            address varchar(240) NOT NULL,
            lat double precision CHECK (lat BETWEEN -90 AND 90),
            lng double precision CHECK (lng BETWEEN -180 AND 180),
            type varchar(30) NOT NULL,
            UNIQUE (id, userowner_id),
            CHECK ((lat IS NULL) = (lng IS NULL))
        );
        CREATE INDEX enderecos_owner ON enderecos (userowner_id, id);
        CREATE TABLE produtos (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            userowner_id bigint NOT NULL REFERENCES users,
            id_local bigint NOT NULL,
            name_product varchar(160) NOT NULL,
            amount integer NOT NULL CHECK (amount >= 0),
            price_cents integer NOT NULL DEFAULT 0 CHECK (price_cents = 0),
            datadisponivel date NOT NULL,
            horarioinicial time NOT NULL,
            horariofinal time NOT NULL,
            available_from timestamptz GENERATED ALWAYS AS (
                (datadisponivel + horarioinicial) AT TIME ZONE 'America/Santarem'
            ) STORED,
            available_until timestamptz GENERATED ALWAYS AS (
                (datadisponivel + horariofinal) AT TIME ZONE 'America/Santarem'
            ) STORED,
            pickup_instructions varchar(500) NOT NULL DEFAULT '',
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            CHECK (horarioinicial < horariofinal),
            FOREIGN KEY (id_local, userowner_id) REFERENCES enderecos (id, userowner_id)
        );
        CREATE INDEX produtos_owner ON produtos (userowner_id, id);
        CREATE INDEX produtos_available ON produtos (available_until, available_from) WHERE amount > 0;
        CREATE TABLE cart_items (
            user_id bigint NOT NULL REFERENCES users ON DELETE CASCADE,
            produto_id bigint NOT NULL REFERENCES produtos ON DELETE CASCADE,
            amount integer NOT NULL CHECK (amount > 0),
            PRIMARY KEY (user_id, produto_id)
        );
        CREATE TABLE reservas (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            user_id bigint NOT NULL REFERENCES users,
            request_key uuid NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            UNIQUE (user_id, request_key)
        );
        CREATE INDEX reservas_owner ON reservas (user_id, id DESC);
        CREATE INDEX reservas_recent ON reservas (created_at);
        CREATE TABLE produtos_reserva (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            reserva_id bigint NOT NULL REFERENCES reservas,
            produto_id bigint REFERENCES produtos ON DELETE SET NULL,
            donor_id bigint NOT NULL REFERENCES users,
            name_product text NOT NULL,
            amount integer NOT NULL CHECK (amount > 0),
            name_place text NOT NULL,
            address text NOT NULL,
            pickup_from timestamptz NOT NULL,
            pickup_until timestamptz NOT NULL,
            pickup_instructions text NOT NULL
        );
        CREATE INDEX produtos_reserva_order ON produtos_reserva (reserva_id, id);
        CREATE INDEX produtos_reserva_donor ON produtos_reserva (donor_id, id DESC);
        CREATE INDEX produtos_reserva_product ON produtos_reserva (produto_id);
        CREATE TABLE audit_log (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            actor_id bigint NOT NULL REFERENCES users,
            action text NOT NULL,
            entity text NOT NULL,
            entity_id bigint NOT NULL,
            before jsonb,
            after jsonb,
            created_at timestamptz NOT NULL DEFAULT now()
        );
        CREATE FUNCTION refuse_audit_mutation() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            RAISE EXCEPTION 'audit_log is append-only';
        END
        $$;
        CREATE TRIGGER audit_append_only BEFORE UPDATE OR DELETE OR TRUNCATE ON audit_log
            FOR EACH STATEMENT EXECUTE FUNCTION refuse_audit_mutation();
        CREATE TABLE outbox (
            event_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
            event_type text NOT NULL,
            payload jsonb NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            published_at timestamptz
        );
        CREATE INDEX outbox_pending ON outbox (created_at, event_id) WHERE published_at IS NULL;"
    )
    .unprepared()
    .await
    .map(|_| ())
}
