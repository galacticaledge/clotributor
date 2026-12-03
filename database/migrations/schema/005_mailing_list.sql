create table if not exists mailing_list (
    email text primary key not null,
    frequency integer not null
);
