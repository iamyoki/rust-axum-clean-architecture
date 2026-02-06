-- Add migration script here
alter table users add column role integer not null default 10;
