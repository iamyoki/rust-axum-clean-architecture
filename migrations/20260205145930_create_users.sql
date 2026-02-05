-- Add migration script here
create table if not exists users (
    id text primary key not null,
    username text not null unique,
    password_hash text not null,
    created_at datetime not null
);

create index if not exists username on users(username);
