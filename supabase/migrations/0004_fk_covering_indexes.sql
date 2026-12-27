-- ZeriusStudy 0004: Covering indexes for composite ownership foreign keys.
create index if not exists class_sessions_subject_user_idx
  on public.class_sessions (subject_id, user_id);
create index if not exists tasks_subject_user_idx
  on public.tasks (subject_id, user_id);
create index if not exists task_files_subject_user_idx
  on public.task_files (subject_id, user_id);
create index if not exists task_files_task_subject_user_idx
  on public.task_files (task_id, subject_id, user_id)
  where task_id is not null;
