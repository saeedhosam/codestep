-- CodeStep multi-course schema (courses -> seasons -> episodes)
-- Public read-only access via RLS for published courses; writes via service role / CLI.

create table if not exists public.courses (
    id uuid primary key default gen_random_uuid(),
    slug text not null unique,
    title text not null,
    tagline text not null default '',
    description text not null default '',
    language text not null default 'rust',
    difficulty text not null default 'Intermediate',
    accent_color text not null default '#22d3ee',
    version integer not null default 1,
    runner_kind text not null default 'rust_gpui'
        check (runner_kind in ('rust_gpui', 'rust_cli', 'none')),
    runner_config jsonb not null default '{}'::jsonb,
    glossary jsonb not null default '{}'::jsonb,
    published boolean not null default true,
    updated_at timestamptz not null default now()
);

create table if not exists public.seasons (
    id uuid primary key default gen_random_uuid(),
    course_id uuid not null references public.courses(id) on delete cascade,
    sort_order integer not null,
    number text not null,
    title text not null,
    unique (course_id, sort_order)
);

create table if not exists public.episodes (
    id uuid primary key default gen_random_uuid(),
    season_id uuid not null references public.seasons(id) on delete cascade,
    sort_order integer not null,
    slug text not null,
    number text not null,
    title text not null,
    subtitle text not null default '',
    active_file text not null default 'src/main.rs',
    project_files jsonb not null default '[]'::jsonb,
    lore text not null default '',
    source text not null default '',
    unique (season_id, slug)
);

create index if not exists idx_seasons_course_sort
    on public.seasons (course_id, sort_order);

create index if not exists idx_episodes_season_sort
    on public.episodes (season_id, sort_order);

alter table public.courses enable row level security;
alter table public.seasons enable row level security;
alter table public.episodes enable row level security;

drop policy if exists "Public can read published courses" on public.courses;
create policy "Public can read published courses"
    on public.courses
    for select
    using (published = true);

drop policy if exists "Public can read seasons of published courses" on public.seasons;
create policy "Public can read seasons of published courses"
    on public.seasons
    for select
    using (
        exists (
            select 1
            from public.courses c
            where c.id = seasons.course_id
              and c.published = true
        )
    );

drop policy if exists "Public can read episodes of published courses" on public.episodes;
create policy "Public can read episodes of published courses"
    on public.episodes
    for select
    using (
        exists (
            select 1
            from public.seasons s
            join public.courses c on c.id = s.course_id
            where s.id = episodes.season_id
              and c.published = true
        )
    );
