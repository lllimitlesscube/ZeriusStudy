-- ZeriusStudy 0001: Core schema, constraints, triggers, and FK/lookup indexes.
-- Note: `pgcrypto` is installed in the `extensions` schema on Supabase.

create extension if not exists pgcrypto with schema extensions;

-- Reusable updated_at trigger function (invoker, safe empty search_path).
create or replace function public.set_updated_at()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  new.updated_at := pg_catalog.now();
  return new;
end;
$$;

-- User profile table (auto-populated on auth.users signup).
create table if not exists public.profiles (
  id uuid primary key references auth.users (id) on delete cascade,
  display_name text not null default '' check (char_length(display_name) <= 100),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Subjects / courses owned by a user.
create table if not exists public.subjects (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null default auth.uid() references auth.users (id) on delete cascade,
  subject_code text not null check (char_length(btrim(subject_code)) between 1 and 32),
  subject_name text not null default '' check (char_length(subject_name) <= 120),
  section text not null check (char_length(btrim(section)) between 1 and 24),
  term text not null default '' check (char_length(term) <= 32),
  color_hex text not null default '#4F46E5' check (color_hex ~ '^#[0-9A-Fa-f]{6}$'),
  notes text not null default '' check (char_length(notes) <= 4000),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  constraint subjects_id_user_unique unique (id, user_id)
);

-- Recurring weekly class slots per subject (1 = Monday ... 7 = Sunday).
create table if not exists public.class_sessions (
  id uuid primary key default gen_random_uuid(),
  subject_id uuid not null,
  user_id uuid not null default auth.uid() references auth.users (id) on delete cascade,
  day_of_week smallint not null check (day_of_week between 1 and 7),
  start_time time not null,
  end_time time not null,
  classroom_number text not null check (char_length(btrim(classroom_number)) between 1 and 40),
  created_at timestamptz not null default now(),
  constraint class_sessions_valid_range check (end_time > start_time),
  constraint class_sessions_subject_owner_fk
    foreign key (subject_id, user_id)
    references public.subjects (id, user_id)
    on delete cascade
);

-- Homework / tasks attached to a subject.
create table if not exists public.tasks (
  id uuid primary key default gen_random_uuid(),
  subject_id uuid not null,
  user_id uuid not null default auth.uid() references auth.users (id) on delete cascade,
  title text not null check (char_length(btrim(title)) between 1 and 200),
  description text not null default '' check (char_length(description) <= 5000),
  due_at timestamptz,
  status text not null default 'todo' check (status in ('todo', 'in_progress', 'done')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  constraint tasks_id_subject_user_unique unique (id, subject_id, user_id),
  constraint tasks_subject_owner_fk
    foreign key (subject_id, user_id)
    references public.subjects (id, user_id)
    on delete cascade
);

-- Uploaded file metadata pointing into the private `study-files` bucket.
-- task_id is nullable so students can upload both task attachments and general subject files.
create table if not exists public.task_files (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null default auth.uid() references auth.users (id) on delete cascade,
  subject_id uuid not null,
  task_id uuid,
  storage_path text not null unique
    check (char_length(btrim(storage_path)) between 1 and 512 and storage_path not like '%..%'),
  file_name text not null check (char_length(btrim(file_name)) between 1 and 255),
  mime_type text not null default 'application/octet-stream' check (char_length(mime_type) <= 127),
  size_bytes bigint not null check (size_bytes > 0 and size_bytes <= 26214400),
  created_at timestamptz not null default now(),
  constraint task_files_subject_owner_fk
    foreign key (subject_id, user_id)
    references public.subjects (id, user_id)
    on delete cascade,
  constraint task_files_task_owner_fk
    foreign key (task_id, subject_id, user_id)
    references public.tasks (id, subject_id, user_id)
    on delete cascade
);

-- Revocable public share links (256-bit random base64url token, owner-only readable).
create table if not exists public.share_links (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null default auth.uid() references auth.users (id) on delete cascade,
  token text not null unique
    default replace(replace(rtrim(encode(extensions.gen_random_bytes(32), 'base64'), '='), '+', '-'), '/', '_')
    check (char_length(token) between 32 and 128),
  label text not null default 'Shared link' check (char_length(btrim(label)) between 1 and 100),
  is_active boolean not null default true,
  include_timetable boolean not null default true,
  include_tasks boolean not null default true,
  include_files boolean not null default true,
  expires_at timestamptz,
  revoked_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Indexes on foreign keys, RLS ownership columns, and common query filters.
create index if not exists subjects_user_id_idx on public.subjects (user_id);
create index if not exists class_sessions_user_day_idx on public.class_sessions (user_id, day_of_week, start_time);
create index if not exists class_sessions_subject_id_idx on public.class_sessions (subject_id);
create index if not exists tasks_user_id_idx on public.tasks (user_id);
create index if not exists tasks_subject_due_idx on public.tasks (subject_id, due_at);
create index if not exists task_files_user_id_idx on public.task_files (user_id);
create index if not exists task_files_subject_id_idx on public.task_files (subject_id);
create index if not exists task_files_task_id_idx on public.task_files (task_id) where task_id is not null;
create index if not exists share_links_user_id_idx on public.share_links (user_id);
create index if not exists share_links_active_token_idx
  on public.share_links (token)
  where is_active = true and revoked_at is null;

-- updated_at triggers.
drop trigger if exists trg_profiles_updated_at on public.profiles;
create trigger trg_profiles_updated_at
  before update on public.profiles
  for each row execute function public.set_updated_at();

drop trigger if exists trg_subjects_updated_at on public.subjects;
create trigger trg_subjects_updated_at
  before update on public.subjects
  for each row execute function public.set_updated_at();

drop trigger if exists trg_tasks_updated_at on public.tasks;
create trigger trg_tasks_updated_at
  before update on public.tasks
  for each row execute function public.set_updated_at();

drop trigger if exists trg_share_links_updated_at on public.share_links;
create trigger trg_share_links_updated_at
  before update on public.share_links
  for each row execute function public.set_updated_at();

-- Auto-create profile row when a new user registers via Supabase Auth.
create or replace function public.handle_new_user()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  raw_name text;
begin
  raw_name := pg_catalog.btrim(coalesce(new.raw_user_meta_data ->> 'display_name', ''));
  if raw_name = '' then
    raw_name := pg_catalog.split_part(coalesce(new.email, 'Student'), '@', 1);
  end if;
  insert into public.profiles (id, display_name)
  values (new.id, pg_catalog.left(raw_name, 100))
  on conflict (id) do nothing;
  return new;
end;
$$;

revoke execute on function public.handle_new_user() from public, anon, authenticated;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();
