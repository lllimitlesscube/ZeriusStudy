// Supabase Edge Function: shared-file-url
// Issues a short-lived (5 minute) download URL for a file in the private
// `study-files` bucket when presented with a valid, active, unrevoked share token.
//
// Deploy with: supabase functions deploy shared-file-url --no-verify-jwt
// Optional secret: ALLOWED_ORIGIN (defaults to "*")

import { createClient } from "npm:@supabase/supabase-js@2";

const UUID_RE =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

const SIGNED_URL_TTL_SECONDS = 300;

function corsHeaders(): HeadersInit {
  return {
    "Access-Control-Allow-Origin": Deno.env.get("ALLOWED_ORIGIN") ?? "*",
    "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
    "Access-Control-Allow-Methods": "POST, OPTIONS",
  };
}

function jsonResponse(body: Record<string, unknown>, status: number): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      ...corsHeaders(),
      "Content-Type": "application/json",
    },
  });
}

Deno.serve(async (req: Request) => {
  if (req.method === "OPTIONS") {
    return new Response("ok", { headers: corsHeaders() });
  }
  if (req.method !== "POST") {
    return jsonResponse({ error: "Method not allowed." }, 405);
  }

  try {
    const supabaseUrl = Deno.env.get("SUPABASE_URL");
    const serviceRoleKey = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY");
    if (!supabaseUrl || !serviceRoleKey) {
      return jsonResponse({ error: "Server configuration missing." }, 500);
    }

    const payload = await req.json().catch(() => null);
    const token = typeof payload?.token === "string" ? payload.token.trim() : "";
    const fileId = typeof payload?.file_id === "string" ? payload.file_id.trim() : "";

    if (token.length < 32 || token.length > 128) {
      return jsonResponse({ error: "Invalid share token." }, 400);
    }
    if (!UUID_RE.test(fileId)) {
      return jsonResponse({ error: "Invalid file ID." }, 400);
    }

    const admin = createClient(supabaseUrl, serviceRoleKey, {
      auth: { persistSession: false, autoRefreshToken: false },
    });

    const { data: link, error: linkError } = await admin
      .from("share_links")
      .select("user_id, is_active, include_files, expires_at, revoked_at")
      .eq("token", token)
      .maybeSingle();

    if (linkError) {
      return jsonResponse({ error: "Unable to verify share link." }, 500);
    }
    if (
      !link ||
      !link.is_active ||
      link.revoked_at !== null ||
      (link.expires_at !== null && new Date(link.expires_at).getTime() <= Date.now())
    ) {
      return jsonResponse({ error: "Share link is invalid, expired, or revoked." }, 404);
    }
    if (!link.include_files) {
      return jsonResponse({ error: "Files are not shared on this link." }, 403);
    }

    const { data: fileRow, error: fileError } = await admin
      .from("task_files")
      .select("storage_path, file_name, mime_type")
      .eq("id", fileId)
      .eq("user_id", link.user_id)
      .maybeSingle();

    if (fileError) {
      return jsonResponse({ error: "Unable to look up file." }, 500);
    }
    if (!fileRow) {
      return jsonResponse({ error: "File not found." }, 404);
    }

    // Force Content-Disposition: attachment so untrusted files (e.g. HTML/SVG)
    // cannot execute scripts inline in a friend's browser.
    const { data: signed, error: signError } = await admin.storage
      .from("study-files")
      .createSignedUrl(fileRow.storage_path, SIGNED_URL_TTL_SECONDS, {
        download: fileRow.file_name,
      });

    if (signError || !signed?.signedUrl) {
      return jsonResponse({ error: "Could not generate download link." }, 500);
    }

    return jsonResponse(
      {
        url: signed.signedUrl,
        file_name: fileRow.file_name,
        mime_type: fileRow.mime_type,
      },
      200,
    );
  } catch (err) {
    console.error("shared-file-url error", err);
    return jsonResponse({ error: "Unexpected server error." }, 500);
  }
});
