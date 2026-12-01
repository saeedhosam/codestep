-- CodeStep Studio admin authentication, RLS write policies, and atomic course upsert/delete RPCs.

create table if not exists public.studio_admins (
    user_id uuid primary key references auth.users(id) on delete cascade,
    email text,
    created_at timestamptz not null default now()
);

alter table public.studio_admins enable row level security;

drop policy if exists "Users can read own studio_admins row" on public.studio_admins;
create policy "Users can read own studio_admins row"
    on public.studio_admins
    for select
    to authenticated
    using (auth.uid() = user_id);

create or replace function public.is_studio_admin()
returns boolean
language sql
stable
security definer
set search_path = public
as $$
    select exists (
        select 1
        from public.studio_admins
        where user_id = auth.uid()
    );
$$;

revoke all on function public.is_studio_admin() from public, anon;
grant execute on function public.is_studio_admin() to authenticated;

drop policy if exists "Studio admins can manage courses" on public.courses;
create policy "Studio admins can manage courses"
    on public.courses
    for all
    to authenticated
    using (public.is_studio_admin())
    with check (public.is_studio_admin());

drop policy if exists "Studio admins can manage seasons" on public.seasons;
create policy "Studio admins can manage seasons"
    on public.seasons
    for all
    to authenticated
    using (public.is_studio_admin())
    with check (public.is_studio_admin());

drop policy if exists "Studio admins can manage episodes" on public.episodes;
create policy "Studio admins can manage episodes"
    on public.episodes
    for all
    to authenticated
    using (public.is_studio_admin())
    with check (public.is_studio_admin());

create or replace function public.admin_upsert_course(payload jsonb)
returns uuid
language plpgsql
security definer
set search_path = public
as $$
declare
    v_input_id uuid;
    v_course_id uuid;
    v_slug text;
    v_title text;
    v_seasons jsonb;
    v_season jsonb;
    v_season_idx integer;
    v_season_id uuid;
    v_episodes jsonb;
    v_episode jsonb;
    v_ep_idx integer;
    v_ep_slug text;
begin
    if not (public.is_studio_admin() or auth.role() = 'service_role') then
        raise exception 'forbidden: studio admin privileges required'
            using errcode = '42501';
    end if;

    v_slug := nullif(trim(coalesce(payload->>'slug', '')), '');
    v_title := nullif(trim(coalesce(payload->>'title', '')), '');
    v_seasons := payload->'seasons';

    if v_slug is null then
        raise exception 'invalid payload: slug is required'
            using errcode = '22023';
    end if;

    if v_title is null then
        raise exception 'invalid payload: title is required'
            using errcode = '22023';
    end if;

    if v_seasons is null
        or jsonb_typeof(v_seasons) <> 'array'
        or jsonb_array_length(v_seasons) = 0
    then
        raise exception 'invalid payload: seasons must be a non-empty array'
            using errcode = '22023';
    end if;

    if nullif(trim(coalesce(payload->>'id', '')), '') is not null then
        v_input_id := (payload->>'id')::uuid;

        insert into public.courses (
            id,
            slug,
            title,
            tagline,
            description,
            language,
            difficulty,
            accent_color,
            version,
            runner_kind,
            runner_config,
            glossary,
            published,
            updated_at
        )
        values (
            v_input_id,
            v_slug,
            v_title,
            coalesce(payload->>'tagline', ''),
            coalesce(payload->>'description', ''),
            coalesce(nullif(payload->>'language', ''), 'rust'),
            coalesce(nullif(payload->>'difficulty', ''), 'Intermediate'),
            coalesce(nullif(payload->>'accent_color', ''), '#22d3ee'),
            coalesce((payload->>'version')::integer, 1),
            coalesce(nullif(payload->>'runner_kind', ''), 'rust_gpui'),
            coalesce(payload->'runner_config', '{}'::jsonb),
            coalesce(payload->'glossary', '{}'::jsonb),
            coalesce((payload->>'published')::boolean, true),
            now()
        )
        on conflict (id) do update set
            slug = excluded.slug,
            title = excluded.title,
            tagline = excluded.tagline,
            description = excluded.description,
            language = excluded.language,
            difficulty = excluded.difficulty,
            accent_color = excluded.accent_color,
            version = excluded.version,
            runner_kind = excluded.runner_kind,
            runner_config = excluded.runner_config,
            glossary = excluded.glossary,
            published = excluded.published,
            updated_at = now()
        returning id into v_course_id;
    else
        insert into public.courses (
            slug,
            title,
            tagline,
            description,
            language,
            difficulty,
            accent_color,
            version,
            runner_kind,
            runner_config,
            glossary,
            published,
            updated_at
        )
        values (
            v_slug,
            v_title,
            coalesce(payload->>'tagline', ''),
            coalesce(payload->>'description', ''),
            coalesce(nullif(payload->>'language', ''), 'rust'),
            coalesce(nullif(payload->>'difficulty', ''), 'Intermediate'),
            coalesce(nullif(payload->>'accent_color', ''), '#22d3ee'),
            coalesce((payload->>'version')::integer, 1),
            coalesce(nullif(payload->>'runner_kind', ''), 'rust_gpui'),
            coalesce(payload->'runner_config', '{}'::jsonb),
            coalesce(payload->'glossary', '{}'::jsonb),
            coalesce((payload->>'published')::boolean, true),
            now()
        )
        on conflict (slug) do update set
            title = excluded.title,
            tagline = excluded.tagline,
            description = excluded.description,
            language = excluded.language,
            difficulty = excluded.difficulty,
            accent_color = excluded.accent_color,
            version = excluded.version,
            runner_kind = excluded.runner_kind,
            runner_config = excluded.runner_config,
            glossary = excluded.glossary,
            published = excluded.published,
            updated_at = now()
        returning id into v_course_id;
    end if;

    -- Replace seasons (and cascading episodes) atomically inside this transaction.
    delete from public.seasons where course_id = v_course_id;

    for v_season, v_season_idx in
        select elem, ord::integer
        from jsonb_array_elements(v_seasons) with ordinality as t(elem, ord)
    loop
        insert into public.seasons (course_id, sort_order, number, title)
        values (
            v_course_id,
            v_season_idx,
            coalesce(v_season->>'number', lpad(v_season_idx::text, 2, '0')),
            coalesce(v_season->>'title', '')
        )
        returning id into v_season_id;

        v_episodes := coalesce(v_season->'episodes', '[]'::jsonb);
        if jsonb_typeof(v_episodes) <> 'array' then
            raise exception 'invalid payload: season % episodes must be an array', v_season_idx
                using errcode = '22023';
        end if;

        for v_episode, v_ep_idx in
            select elem, ord::integer
            from jsonb_array_elements(v_episodes) with ordinality as e(elem, ord)
        loop
            v_ep_slug := nullif(trim(coalesce(v_episode->>'slug', v_episode->>'id', '')), '');
            if v_ep_slug is null then
                raise exception 'invalid payload: season % episode % is missing slug/id',
                    v_season_idx, v_ep_idx
                    using errcode = '22023';
            end if;

            insert into public.episodes (
                season_id,
                sort_order,
                slug,
                number,
                title,
                subtitle,
                active_file,
                project_files,
                lore,
                source
            )
            values (
                v_season_id,
                v_ep_idx,
                v_ep_slug,
                coalesce(v_episode->>'number', lpad(v_ep_idx::text, 2, '0')),
                coalesce(v_episode->>'title', ''),
                coalesce(v_episode->>'subtitle', ''),
                coalesce(nullif(v_episode->>'active_file', ''), 'src/main.rs'),
                coalesce(v_episode->'project_files', '[]'::jsonb),
                coalesce(v_episode->>'lore', ''),
                coalesce(v_episode->>'source', '')
            );
        end loop;
    end loop;

    return v_course_id;
end;
$$;

create or replace function public.admin_delete_course(target_id uuid)
returns void
language plpgsql
security definer
set search_path = public
as $$
begin
    if not (public.is_studio_admin() or auth.role() = 'service_role') then
        raise exception 'forbidden: studio admin privileges required'
            using errcode = '42501';
    end if;

    delete from public.courses where id = target_id;
end;
$$;

revoke all on function public.admin_upsert_course(jsonb) from public, anon;
grant execute on function public.admin_upsert_course(jsonb) to authenticated, service_role;
revoke all on function public.admin_delete_course(uuid) from public, anon;
grant execute on function public.admin_delete_course(uuid) to authenticated, service_role;

-- Bootstrap a Studio Admin in the Supabase SQL Editor (replace the email with your Auth user):
-- insert into public.studio_admins (user_id, email)
-- select id, email from auth.users where email = 'you@example.com'
-- on conflict (user_id) do nothing;
