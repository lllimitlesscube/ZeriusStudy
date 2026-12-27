-- ZeriusStudy 0002: Explicit table grants, strict Row-Level Security (RLS),
-- and private `study-files` Storage bucket with owner-only policies.

-- Explicit Data API grants:
-- - `anon` gets NO direct table access (share links are read via RPC only).
-- - `authenticated` gets CRUD subject to RLS policies below.
revoke all on table
  public.profiles,
  public.subjects,
  public.class_sessions,
  public.tasks,
  public.task_files,
  public.share_links
from anon;

grant select, insert, update on table public.profiles to authenticated;
grant select, insert, update, delete on table
  public.subjects,
  public.class_sessions,
  public.tasks,
  public.task_files,
  public.share_links
to authenticated;

-- Enable RLS on every table in the exposed `public` schema.
alter table public.profiles enable row level security;
alter table public.subjects enable row level security;
alter table public.class_sessions enable row level security;
alter table public.tasks enable row level security;
alter table public.task_files enable row level security;
alter table public.share_links enable row level security;

-- profiles
create policy profiles_select_own on public.profiles
  for select to authenticated
  using ((select auth.uid()) = id);

create policy profiles_insert_own on public.profiles
  for insert to authenticated
  with check ((select auth.uid()) = id);

create policy profiles_update_own on public.profiles
  for update to authenticated
  using ((select auth.uid()) = id)
  with check ((select auth.uid()) = id);

-- subjects
create policy subjects_select_own on public.subjects
  for select to authenticated
  using ((select auth.uid()) = user_id);

create policy subjects_insert_own on public.subjects
  for insert to authenticated
  with check ((select auth.uid()) = user_id);

create policy subjects_update_own on public.subjects
  for update to authenticated
  using ((select auth.uid()) = user_id)
  with check ((select auth.uid()) = user_id);

create policy subjects_delete_own on public.subjects
  for delete to authenticated
  using ((select auth.uid()) = user_id);

-- class_sessions
create policy class_sessions_select_own on public.class_sessions
  for select to authenticated
  using ((select auth.uid()) = user_id);

create policy class_sessions_insert_own on public.class_sessions
  for insert to authenticated
  with check ((select auth.uid()) = user_id);

create policy class_sessions_update_own on public.class_sessions
  for update to authenticated
  using ((select auth.uid()) = user_id)
  with check ((select auth.uid()) = user_id);

create policy class_sessions_delete_own on public.class_sessions
  for delete to authenticated
  using ((select auth.uid()) = user_id);

-- tasks
create policy tasks_select_own on public.tasks
  for select to authenticated
  using ((select auth.uid()) = user_id);

create policy tasks_insert_own on public.tasks
  for insert to authenticated
  with check ((select auth.uid()) = user_id);

create policy tasks_update_own on public.tasks
  for update to authenticated
  using ((select auth.uid()) = user_id)
  with check ((select auth.uid()) = user_id);

create policy tasks_delete_own on public.tasks
  for delete to authenticated
  using ((select auth.uid()) = user_id);

-- task_files (also enforces that storage_path begins with `<user_id>/<subject_id>/`)
create policy task_files_select_own on public.task_files
  for select to authenticated
  using ((select auth.uid()) = user_id);

create policy task_files_insert_own on public.task_files
  for insert to authenticated
  with check (
    (select auth.uid()) = user_id
    and storage_path like ((select auth.uid())::text || '/' || subject_id::text || '/%')
  );

create policy task_files_update_own on public.task_files
  for update to authenticated
  using ((select auth.uid()) = user_id)
  with check (
    (select auth.uid()) = user_id
    and storage_path like ((select auth.uid())::text || '/' || subject_id::text || '/%')
  );

create policy task_files_delete_own on public.task_files
  for delete to authenticated
  using ((select auth.uid()) = user_id);

-- share_links (owner-only; friends read solely through get_shared_study_space RPC)
create policy share_links_select_own on public.share_links
  for select to authenticated
  using ((select auth.uid()) = user_id);

create policy share_links_insert_own on public.share_links
  for insert to authenticated
  with check ((select auth.uid()) = user_id);

create policy share_links_update_own on public.share_links
  for update to authenticated
  using ((select auth.uid()) = user_id)
  with check ((select auth.uid()) = user_id);

create policy share_links_delete_own on public.share_links
  for delete to authenticated
  using ((select auth.uid()) = user_id);

-- Private Storage bucket (25 MiB per file, never world-readable).
insert into storage.buckets (id, name, public, file_size_limit)
values ('study-files', 'study-files', false, 26214400)
on conflict (id) do update
set public = false,
    file_size_limit = 26214400;

-- Storage RLS: users may only access objects inside their own `<auth.uid()>/...` prefix.
-- SELECT + INSERT + UPDATE are all included so upserts work cleanly alongside DELETE.
create policy study_files_select_own on storage.objects
  for select to authenticated
  using (
    bucket_id = 'study-files'
    and (storage.foldername(name))[1] = (select auth.uid())::text
  );

create policy study_files_insert_own on storage.objects
  for insert to authenticated
  with check (
    bucket_id = 'study-files'
    and (storage.foldername(name))[1] = (select auth.uid())::text
  );

create policy study_files_update_own on storage.objects
  for update to authenticated
  using (
    bucket_id = 'study-files'
    and (storage.foldername(name))[1] = (select auth.uid())::text
  )
  with check (
    bucket_id = 'study-files'
    and (storage.foldername(name))[1] = (select auth.uid())::text
  );

create policy study_files_delete_own on storage.objects
  for delete to authenticated
  using (
    bucket_id = 'study-files'
    and (storage.foldername(name))[1] = (select auth.uid())::text
  );
