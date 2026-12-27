-- ZeriusStudy 0003: Controlled read-only share RPC.
-- Friends do NOT get direct table access; this function verifies an active,
-- unrevoked, unexpired opaque 256-bit token and returns only non-PII fields
-- permitted by the share link's flags (no user_id, email, or storage_path).

create or replace function public.get_shared_study_space(p_token text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  v_link public.share_links%rowtype;
  v_display_name text;
  v_subjects jsonb;
  v_sessions jsonb;
  v_tasks jsonb;
  v_files jsonb;
begin
  if p_token is null or pg_catalog.char_length(p_token) < 32 or pg_catalog.char_length(p_token) > 128 then
    return null;
  end if;

  select sl.*
  into v_link
  from public.share_links sl
  where sl.token = p_token
    and sl.is_active = true
    and sl.revoked_at is null
    and (sl.expires_at is null or sl.expires_at > pg_catalog.now())
  limit 1;

  if not found then
    return null;
  end if;

  select coalesce(nullif(pg_catalog.btrim(p.display_name), ''), 'Student')
  into v_display_name
  from public.profiles p
  where p.id = v_link.user_id;

  if v_display_name is null then
    v_display_name := 'Student';
  end if;

  if v_link.include_timetable or v_link.include_tasks or v_link.include_files then
    select coalesce(
      pg_catalog.jsonb_agg(
        pg_catalog.jsonb_build_object(
          'id', s.id,
          'subject_code', s.subject_code,
          'subject_name', s.subject_name,
          'section', s.section,
          'term', s.term,
          'color_hex', s.color_hex,
          'notes', s.notes,
          'created_at', s.created_at,
          'updated_at', s.updated_at
        )
        order by s.subject_code, s.section
      ),
      '[]'::jsonb
    )
    into v_subjects
    from public.subjects s
    where s.user_id = v_link.user_id;
  else
    v_subjects := '[]'::jsonb;
  end if;

  if v_link.include_timetable then
    select coalesce(
      pg_catalog.jsonb_agg(
        pg_catalog.jsonb_build_object(
          'id', cs.id,
          'subject_id', cs.subject_id,
          'day_of_week', cs.day_of_week,
          'start_time', cs.start_time,
          'end_time', cs.end_time,
          'classroom_number', cs.classroom_number,
          'created_at', cs.created_at
        )
        order by cs.day_of_week, cs.start_time
      ),
      '[]'::jsonb
    )
    into v_sessions
    from public.class_sessions cs
    where cs.user_id = v_link.user_id;
  else
    v_sessions := '[]'::jsonb;
  end if;

  if v_link.include_tasks then
    select coalesce(
      pg_catalog.jsonb_agg(
        pg_catalog.jsonb_build_object(
          'id', t.id,
          'subject_id', t.subject_id,
          'title', t.title,
          'description', t.description,
          'due_at', t.due_at,
          'status', t.status,
          'created_at', t.created_at,
          'updated_at', t.updated_at
        )
        order by t.due_at asc nulls last, t.created_at desc
      ),
      '[]'::jsonb
    )
    into v_tasks
    from public.tasks t
    where t.user_id = v_link.user_id;
  else
    v_tasks := '[]'::jsonb;
  end if;

  if v_link.include_files then
    select coalesce(
      pg_catalog.jsonb_agg(
        pg_catalog.jsonb_build_object(
          'id', tf.id,
          'subject_id', tf.subject_id,
          'task_id', tf.task_id,
          'file_name', tf.file_name,
          'mime_type', tf.mime_type,
          'size_bytes', tf.size_bytes,
          'created_at', tf.created_at
        )
        order by tf.created_at desc
      ),
      '[]'::jsonb
    )
    into v_files
    from public.task_files tf
    where tf.user_id = v_link.user_id;
  else
    v_files := '[]'::jsonb;
  end if;

  return pg_catalog.jsonb_build_object(
    'owner_display_name', v_display_name,
    'label', v_link.label,
    'include_timetable', v_link.include_timetable,
    'include_tasks', v_link.include_tasks,
    'include_files', v_link.include_files,
    'expires_at', v_link.expires_at,
    'subjects', v_subjects,
    'class_sessions', v_sessions,
    'tasks', v_tasks,
    'task_files', v_files
  );
end;
$$;

revoke execute on function public.get_shared_study_space(text) from public;
grant execute on function public.get_shared_study_space(text) to anon, authenticated;
