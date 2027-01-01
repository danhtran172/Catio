-- The gift codes of Catio. Paste all of it into the SQL editor of the Supabase project and run it; running it again changes nothing that is there.
-- The program may only call `redeem`, the page that looks after the codes only `gift_enter` and `gift_desk`. Nobody outside can read the tables: they are in a schema of their own that the API does not show.
-- How to make a code is in the README, at "Gift codes".

create schema if not exists gift;
revoke all on schema gift from public;

create table if not exists gift.codes (
    id bigint generated always as identity primary key,
    -- As the program sends it: capitals and digits, nothing between them.
    code text not null unique check (code ~ '^[A-Z0-9]{4,16}$'),
    kind text not null check (kind in ('bunny', 'coins')),
    coins integer not null default 0,
    -- For so many computers. Nothing: for everybody.
    uses integer check (uses > 0),
    used integer not null default 0,
    -- Nothing: for ever.
    ends timestamptz,
    active boolean not null default true,
    note text,
    made timestamptz not null default now(),
    constraint coins_go_with_their_kind check (case kind when 'coins' then coins between 1 and 10000 else coins = 0 end)
);
-- Which computer has had which. A computer is a number it has made up, and nothing else is known about it.
create table if not exists gift.claims (
    code_id bigint not null references gift.codes on delete cascade,
    machine uuid not null,
    at timestamptz not null default now(),
    primary key (code_id, machine)
);
-- Wrong codes of the last hour, so that nobody can try them all. Who it was is only there as a sum with some salt.
create table if not exists gift.misses (
    who text not null,
    at timestamptz not null default now()
);
create index if not exists misses_who_at on gift.misses (who, at);
create index if not exists misses_at on gift.misses (at);
create table if not exists gift.salt (
    one boolean primary key default true check (one),
    salt text not null default gen_random_uuid()::text
);
insert into gift.salt default values on conflict do nothing;
-- The password of the page, as bcrypt keeps it. Without one nobody gets in.
create table if not exists gift.door (
    one boolean primary key default true check (one),
    pass text not null
);
-- Who is in. Only the sum of a key is here.
create table if not exists gift.keys (
    key text primary key,
    ends timestamptz not null
);

alter table gift.codes enable row level security;
alter table gift.claims enable row level security;
alter table gift.misses enable row level security;
alter table gift.salt enable row level security;
alter table gift.door enable row level security;
alter table gift.keys enable row level security;
revoke all on all tables in schema gift from public, anon, authenticated;

-- Where a question comes from, as a sum with the salt.
create or replace function gift.who()
returns text
language sql
set search_path = ''
as $$
    select encode(sha256(convert_to(s.salt || coalesce(h.head ->> 'cf-connecting-ip', split_part(h.head ->> 'x-forwarded-for', ',', 1), ''), 'UTF8')), 'hex')
        from gift.salt s, (select nullif(current_setting('request.headers', true), '')::json as head) h;
$$;
revoke all on function gift.who() from public;

-- What the program asks. `p_knows` is every kind of present this version can give: a code for another one is not used up by it.
-- `is` in the answer: yes, wrong, gone (no uses left), late (it has ended), newer (this version is too old for it), slow (too many wrong ones).
create or replace function public.redeem(p_code text, p_machine uuid, p_knows text[])
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
    me text := gift.who();
    c gift.codes;
begin
    -- Also what keeps the project awake asks this.
    if coalesce(p_code, '') = '' or p_machine is null then
        return jsonb_build_object('is', 'wrong');
    end if;
    -- One after the other, or many at once would all be the first.
    perform pg_advisory_xact_lock(hashtextextended(me, 0));
    if (select count(*) from gift.misses m where m.who = me and m.at > now() - interval '1 hour') >= 20 then
        return jsonb_build_object('is', 'slow');
    end if;

    select * into c from gift.codes k where k.code = p_code and k.active for update;
    if not found then
        delete from gift.misses m where m.at < now() - interval '1 hour';
        insert into gift.misses (who) values (me);
        return jsonb_build_object('is', 'wrong');
    end if;
    if not c.kind = any (coalesce(p_knows, '{}')) then
        return jsonb_build_object('is', 'newer');
    end if;
    -- The same computer again gets the same answer: the first one may never have arrived. The program knows which ones it has had.
    if not exists (select 1 from gift.claims l where l.code_id = c.id and l.machine = p_machine) then
        if c.ends <= now() then
            return jsonb_build_object('is', 'late');
        end if;
        if c.used >= c.uses then
            return jsonb_build_object('is', 'gone');
        end if;
        insert into gift.claims (code_id, machine) values (c.id, p_machine);
        update gift.codes k set used = k.used + 1 where k.id = c.id;
    end if;
    return jsonb_build_object('is', 'yes', 'id', c.id, 'kind', c.kind, 'coins', c.coins);
end
$$;
revoke all on function public.redeem(text, uuid, text[]) from public;
grant execute on function public.redeem(text, uuid, text[]) to anon, authenticated;

-- A new code, for you in the SQL editor. Without one of your own it makes one up that nobody can guess.
create or replace function gift.make(kind text, coins integer default 0, uses integer default null, ends timestamptz default null, code text default null, note text default null)
returns text
language plpgsql
set search_path = ''
as $$
declare
    -- Without those that look like another one.
    letters constant text := 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
    dice bytea := sha256(uuid_send(gen_random_uuid()) || uuid_send(gen_random_uuid()));
    fresh text := upper(regexp_replace(make.code, '[^A-Za-z0-9]', '', 'g'));
begin
    if fresh is null then
        select string_agg(substr(letters, (get_byte(dice, i) & 31) + 1, 1), '') into fresh from generate_series(0, 11) i;
    end if;
    insert into gift.codes (code, kind, coins, uses, ends, note) values (fresh, make.kind, make.coins, make.uses, make.ends, make.note);
    return fresh;
end
$$;
revoke all on function gift.make(text, integer, integer, timestamptz, text, text) from public;

-- The page. A new password, for you in the SQL editor; whoever is in has to come in again.
create or replace function gift.lock(pass text)
returns void
language plpgsql
set search_path = ''
as $$
begin
    insert into gift.door (pass) values (extensions.crypt(lock.pass, extensions.gen_salt('bf', 10))) on conflict (one) do update set pass = excluded.pass;
    delete from gift.keys;
end
$$;
revoke all on function gift.lock(text) from public;

-- In with the password, and a key for twelve hours comes back. `is`: yes, wrong, slow (ten wrong ones within an hour).
create or replace function public.gift_enter(p_pass text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
    me text := gift.who() || ' door';
    fresh text := replace(gen_random_uuid()::text || gen_random_uuid()::text, '-', '');
begin
    perform pg_advisory_xact_lock(hashtextextended(me, 0));
    if (select count(*) from gift.misses m where m.who = me and m.at > now() - interval '1 hour') >= 10 then
        return jsonb_build_object('is', 'slow');
    end if;
    if not exists (select 1 from gift.door d where d.pass = extensions.crypt(p_pass, d.pass)) then
        delete from gift.misses m where m.at < now() - interval '1 hour';
        insert into gift.misses (who) values (me);
        return jsonb_build_object('is', 'wrong');
    end if;
    delete from gift.keys k where k.ends < now();
    insert into gift.keys (key, ends) values (encode(sha256(convert_to(fresh, 'UTF8')), 'hex'), now() + interval '12 hours');
    return jsonb_build_object('is', 'yes', 'key', fresh);
end
$$;
revoke all on function public.gift_enter(text) from public, authenticated;
grant execute on function public.gift_enter(text) to anon;

-- Everything the page does, with that key: list, make, turn (on or off), leave. All the codes come back with it.
-- `is`: yes, locked (no such key any more), twice (there is such a code), bad (it cannot be like that).
create or replace function public.gift_desk(p_key text, p_do text, p_with jsonb default '{}')
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
    mine text := encode(sha256(convert_to(coalesce(p_key, ''), 'UTF8')), 'hex');
    fresh text;
begin
    if not exists (select 1 from gift.keys k where k.key = mine and k.ends > now()) then
        return jsonb_build_object('is', 'locked');
    end if;
    begin
        case p_do
            when 'list' then
                null;
            when 'make' then
                fresh := gift.make(p_with ->> 'kind', coalesce((p_with ->> 'coins')::integer, 0), (p_with ->> 'uses')::integer, (p_with ->> 'ends')::timestamptz, nullif(p_with ->> 'code', ''), nullif(p_with ->> 'note', ''));
            when 'turn' then
                update gift.codes c set active = (p_with ->> 'active')::boolean where c.id = (p_with ->> 'id')::bigint;
            when 'leave' then
                delete from gift.keys k where k.key = mine;
                return jsonb_build_object('is', 'yes');
        end case;
    exception
        when unique_violation then
            return jsonb_build_object('is', 'twice');
        when integrity_constraint_violation or data_exception or case_not_found then
            return jsonb_build_object('is', 'bad');
    end;
    return jsonb_build_object('is', 'yes', 'made', fresh, 'codes', coalesce((
        select jsonb_agg(jsonb_build_object('id', c.id, 'code', c.code, 'kind', c.kind, 'coins', c.coins, 'uses', c.uses, 'used', c.used, 'ends', c.ends, 'active', c.active, 'note', c.note) order by c.id desc)
            from gift.codes c), '[]'));
end
$$;
revoke all on function public.gift_desk(text, text, jsonb) from public, authenticated;
grant execute on function public.gift_desk(text, text, jsonb) to anon;
