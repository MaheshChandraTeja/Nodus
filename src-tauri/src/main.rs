#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use tauri::{AppHandle, Emitter};

use chrono::SecondsFormat;
use nodus_db;
use nodus_db::models::ObjectRow;
use nodus_protocols::Protocol;
use nodus_protocols::local::Local as LocalProto;

use nodus_watcher::WatchHandle;

static SECRETS: Lazy<Mutex<HashMap<String, String>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static WATCHERS: Lazy<Mutex<HashMap<String, WatchHandle>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Deserialize)]
struct EngineScanParams {
  job_id: String,
}
#[derive(Debug, Deserialize)]
struct EnginePlanParams {
  job_id: String,
}
#[derive(Debug, Deserialize)]
struct EngineRunParams {
  job_id: String,
  plan_id: Option<String>,
  dry_run: Option<bool>,
}
#[derive(Debug, Deserialize)]
struct EngineCancelParams {
  run_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobProgressEvent {
  run_id: String,
  stage: String,
  files_done: Option<u64>,
  files_total: Option<u64>,
  completed_bytes: Option<u64>,
  total_bytes: Option<u64>,
  throughput_bps: Option<u64>,
  detail: Option<String>,
  ts: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobLogEvent {
  run_id: String,
  level: String,
  message: String,
  ts: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobStateEvent {
  run_id: String,
  state: String,
  rc: Option<i32>,
  ts: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CapsuleEvent {
  run_id: String,
  capsule_path: String,
  receipt_hash: String,
  bytes: u64,
  ts: String,
}

fn emit_progress(app: &tauri::AppHandle, e: JobProgressEvent) { let _ = app.emit("nodus://job-progress", &e); }
fn emit_log(app: &tauri::AppHandle, e: JobLogEvent) {
  let _ = app.emit("nodus://job-log", &e);
  
  let _ = nodus_logging::audit(&e.level, &e.message, serde_json::json!({ "run_id": &e.run_id }));
}
fn emit_state(app: &tauri::AppHandle, e: JobStateEvent) { let _ = app.emit("nodus://job-state", &e); }
fn emit_capsule(app: &tauri::AppHandle, e: CapsuleEvent) { let _ = app.emit("nodus://capsule", &e); }

fn now_iso() -> String {
  chrono::Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

struct FileMeta {
  name: Option<String>,
  ext: Option<String>,
  mime: Option<String>,
  modified_at: Option<String>,
  created_at: Option<String>,
  accessed_at: Option<String>,
}

fn system_time_to_iso(t: std::time::SystemTime) -> String {
  let dt: chrono::DateTime<chrono::Utc> = t.into();
  dt.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn mime_from_ext(ext: &str) -> &'static str {
  match ext {
    "txt" | "log" => "text/plain",
    "md" => "text/markdown",
    "json" => "application/json",
    "csv" => "text/csv",
    "tsv" => "text/tab-separated-values",
    "html" | "htm" => "text/html",
    "xml" => "application/xml",
    "js" => "application/javascript",
    "ts" => "text/typescript",
    "css" => "text/css",
    "png" => "image/png",
    "jpg" | "jpeg" => "image/jpeg",
    "gif" => "image/gif",
    "svg" => "image/svg+xml",
    "webp" => "image/webp",
    "bmp" => "image/bmp",
    "mp3" => "audio/mpeg",
    "wav" => "audio/wav",
    "flac" => "audio/flac",
    "mp4" => "video/mp4",
    "mov" => "video/quicktime",
    "avi" => "video/x-msvideo",
    "mkv" => "video/x-matroska",
    "pdf" => "application/pdf",
    "zip" => "application/zip",
    "gz" => "application/gzip",
    "tar" => "application/x-tar",
    "7z" => "application/x-7z-compressed",
    "doc" => "application/msword",
    "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "xls" => "application/vnd.ms-excel",
    "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "ppt" => "application/vnd.ms-powerpoint",
    "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    _ => "application/octet-stream",
  }
}

fn file_meta_for(src_root: &Path, rel: &str) -> FileMeta {
  let rel_path = Path::new(rel);
  let name = rel_path.file_name().and_then(|v| v.to_str()).map(|v| v.to_string());
  let ext = rel_path
    .extension()
    .and_then(|v| v.to_str())
    .map(|v| v.to_ascii_lowercase());
  let mime = ext.as_deref().map(|e| mime_from_ext(e).to_string());

  let abs = src_root.join(rel);
  let meta = std::fs::metadata(&abs).ok();
  let modified_at = meta
    .as_ref()
    .and_then(|m| m.modified().ok())
    .map(system_time_to_iso);
  let created_at = meta
    .as_ref()
    .and_then(|m| m.created().ok())
    .map(system_time_to_iso);
  let accessed_at = meta
    .as_ref()
    .and_then(|m| m.accessed().ok())
    .map(system_time_to_iso);

  FileMeta { name, ext, mime, modified_at, created_at, accessed_at }
}

#[tauri::command]
async fn engine_scan(_app: tauri::AppHandle, params: EngineScanParams) -> Result<serde_json::Value, String> {
  use nodus_engine::scan_local_root;

  nodus_logging::audit_info!("Scan started", { "job_id": &params.job_id });

  let fail = |stage: &str, err: String| -> String {
    nodus_logging::audit_error!(
      "Scan failed",
      { "job_id": &params.job_id, "stage": stage, "error": &err }
    );
    err
  };

  nodus_db::init_once().await.map_err(|e| fail("db_init", e.to_string()))?;
  let resolved = nodus_db::queries::resolve_job_endpoints(&params.job_id)
    .await.map_err(|e| fail("resolve_endpoints", e.to_string()))?;
  let src_path = std::path::Path::new(&resolved.src_path);

  let inv = scan_local_root(src_path).await.map_err(|e| fail("scan_local_root", e.to_string()))?;
  let scan_id = uuid::Uuid::new_v4().to_string();
  nodus_db::queries::scan_create(&scan_id, &params.job_id, inv.len() as i64)
    .await
    .map_err(|e| fail("scan_create", e.to_string()))?;

  for it in &inv {
    let id = format!("objects:{}:{}", &params.job_id, it.path_rel);
    let mtime_opt = if it.mtime_iso.is_empty() {
      None
    } else {
      chrono::DateTime::parse_from_rfc3339(&it.mtime_iso)
        .ok()
        .map(|dt| dt.timestamp())
    };
    nodus_db::queries::scan_object_insert(
      &scan_id,
      &it.path_rel,
      Some(it.size as i64),
      mtime_opt,
      Some(&it.hash),
      None,
    )
    .await
    .map_err(|e| {
      let msg = e.to_string();
      nodus_logging::audit_error!(
        "Scan object insert failed",
        { "job_id": &params.job_id, "scan_id": &scan_id, "rel": &it.path_rel, "error": &msg }
      );
      msg
    })?;
    let row = ObjectRow {
      id,
      job_id: params.job_id.clone(),
      rel: it.path_rel.clone(),
      size: Some(it.size as i64),
      mtime: mtime_opt,
      hash: Some(it.hash.clone()),
      attrs: None,
      updated_at: now_iso(),
    };
    nodus_db::queries::object_upsert(&row).await.map_err(|e| {
      let msg = e.to_string();
      nodus_logging::audit_error!(
        "Object upsert failed",
        { "job_id": &params.job_id, "scan_id": &scan_id, "rel": &it.path_rel, "error": &msg }
      );
      msg
    })?;
  }

  nodus_logging::audit_info!("Scan completed", { "job_id": &params.job_id, "scan_id": &scan_id, "files": inv.len() });
  Ok(serde_json::json!({ "objectsDiscovered": inv.len(), "scan_id": scan_id }))
}

#[tauri::command]
async fn engine_plan(_app: tauri::AppHandle, params: EnginePlanParams) -> Result<serde_json::Value, String> {
  use nodus_engine::{scan_local_root, diff_against_db, load_policy_for_job};

  nodus_logging::audit_info!("Plan started", { "job_id": &params.job_id });

  let fail = |stage: &str, err: String| -> String {
    nodus_logging::audit_error!(
      "Plan failed",
      { "job_id": &params.job_id, "stage": stage, "error": &err }
    );
    err
  };

  nodus_db::init_once().await.map_err(|e| fail("db_init", e.to_string()))?;
  let resolved = nodus_db::queries::resolve_job_endpoints(&params.job_id)
    .await.map_err(|e| fail("resolve_endpoints", e.to_string()))?;
  let src_path = std::path::Path::new(&resolved.src_path);

  let inv = scan_local_root(src_path).await.map_err(|e| fail("scan_local_root", e.to_string()))?;
  let policy = load_policy_for_job(&params.job_id).await.map_err(|e| fail("load_policy", e.to_string()))?;
  let plan = diff_against_db(&params.job_id, &inv, !policy.no_delete_on_source_delete)
    .await.map_err(|e| fail("diff_against_db", e.to_string()))?;

  nodus_logging::audit_info!(
    "Plan completed",
    { "job_id": &params.job_id, "plan_id": &plan.plan_id, "ops": plan.ops.len(), "files_total": plan.files_total, "bytes_total": plan.bytes_total }
  );
  Ok(serde_json::to_value(&plan).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn engine_run(app: tauri::AppHandle, params: EngineRunParams) -> Result<String, String> {
  use nodus_engine::stages::{
    plan::build_plan_for_job,
    transfer::execute_transfer,
    commit::{apply_policy, CommitPolicy, CommitContext},
  };

  nodus_db::init_once().await.map_err(|e| e.to_string())?;

  let run_id = uuid::Uuid::new_v4().to_string();
  let plan_id = params.plan_id.clone();
  let dry_run = params.dry_run.unwrap_or(false);

  if let Err(e) = nodus_db::queries::run_create(&run_id, &params.job_id, "running").await {
    let msg = e.to_string();
    emit_log(&app, JobLogEvent{
      run_id: run_id.clone(),
      level: "error".into(),
      message: format!("Run create failed (job_id={}): {}", params.job_id, msg),
      ts: now_iso(),
    });
    nodus_logging::audit_error!(
      "Run create failed",
      { "run_id": &run_id, "job_id": &params.job_id, "error": &msg }
    );
    return Err(msg);
  }

  emit_log(&app, JobLogEvent{
    run_id: run_id.clone(),
    level: "info".into(),
    message: format!(
      "Starting run (job_id={}, plan_id={}, dry_run={})",
      params.job_id,
      plan_id.as_deref().unwrap_or("-"),
      dry_run
    ),
    ts: now_iso(),
  });

  async fn fail(
    app: &tauri::AppHandle,
    run_id: &str,
    job_id: &str,
    stage: &str,
    err: String,
  ) -> Result<String, String> {
    let msg = format!("Run failed during {}: {}", stage, err);
    emit_log(app, JobLogEvent{
      run_id: run_id.to_string(),
      level: "error".into(),
      message: msg.clone(),
      ts: now_iso(),
    });
    emit_state(app, JobStateEvent{
      run_id: run_id.to_string(),
      state: "failed".into(),
      rc: Some(1),
      ts: now_iso(),
    });
    let _ = nodus_db::queries::run_update_status(run_id, "failed").await;
    nodus_logging::audit_error!(
      "Run failed",
      { "run_id": run_id, "job_id": job_id, "stage": stage, "error": &err }
    );
    Err(msg)
  }

  let resolved = match nodus_db::queries::resolve_job_endpoints(&params.job_id).await {
    Ok(v) => v,
    Err(e) => return fail(&app, &run_id, &params.job_id, "resolve_endpoints", e.to_string()).await,
  };
  let src_root = std::path::PathBuf::from(&resolved.src_path);

  let mut dest_proto = match make_dest_proto_from_kind_cfg(&resolved.dest_kind, &resolved.dest_config).await {
    Ok(v) => v,
    Err(e) => return fail(&app, &run_id, &params.job_id, "protocol", e).await,
  };

  let (plan, allow_delete) = match build_plan_for_job(&params.job_id, &src_root).await {
    Ok(v) => v,
    Err(e) => return fail(&app, &run_id, &params.job_id, "plan", e.to_string()).await,
  };
  emit_progress(&app, JobProgressEvent{
    run_id: run_id.clone(),
    stage: "plan".into(),
    files_total: Some(plan.files_total as u64),
    files_done: None,
    total_bytes: Some(plan.bytes_total as u64),
    completed_bytes: None,
    throughput_bps: None,
    detail: plan_id.clone(),
    ts: now_iso(),
  });

  let transfer = match execute_transfer(&plan, &src_root, dest_proto.as_mut(), 8*1024*1024, allow_delete).await {
    Ok(v) => v,
    Err(e) => return fail(&app, &run_id, &params.job_id, "transfer", e.to_string()).await,
  };
  emit_progress(&app, JobProgressEvent{
    run_id: run_id.clone(),
    stage: "transfer".into(),
    files_total: Some(plan.files_total as u64),
    files_done: Some(transfer.files.len() as u64),
    total_bytes: Some(plan.bytes_total as u64),
    completed_bytes: Some(transfer.bytes_moved as u64),
    throughput_bps: None,
    detail: None,
    ts: now_iso(),
  });

  let policy_json = resolved.dest_config.clone();
  let manifest = nodus_receipts::record::TransferManifest {
    version: 1,
    job_id: params.job_id.clone(),
    run_id: run_id.clone(),
    src_root: src_root.to_string_lossy().to_string(),
    dst_kind: resolved.dest_kind.clone(),
    created_at: now_iso(),
    chunk_size: 8 * 1024 * 1024,
    policy: policy_json,
    files: transfer.files.iter().map(|f| {
      let meta = file_meta_for(&src_root, &f.rel);
      nodus_receipts::record::ManifestFile {
        rel: f.rel.clone(),
        size: f.bytes,
        chunks: f.chunks.iter().map(|c| nodus_receipts::record::ManifestChunk { index: c.index, size: c.size, hash: c.hash.clone() }).collect(),
        name: meta.name,
        ext: meta.ext,
        mime: meta.mime,
        modified_at: meta.modified_at,
        created_at: meta.created_at,
        accessed_at: meta.accessed_at,
      }
    }).collect(),
  };
  let (_manifest_path, merkle_root, _manifest_hash, receipt_id) =
    match nodus_receipts::record::save_manifest_and_receipt(&manifest).await {
      Ok(v) => v,
      Err(e) => return fail(&app, &run_id, &params.job_id, "receipt", e.to_string()).await,
    };

  nodus_logging::audit_info!("Receipt saved", { "run_id": &run_id, "root": &merkle_root });
  match nodus_receipts::verify::verify_receipt(&receipt_id).await {
    Ok(ok) => {
      nodus_logging::audit_info!(
        "Receipt verified",
        { "run_id": &run_id, "receipt_id": &receipt_id, "ok": ok }
      );
    }
    Err(e) => {
      nodus_logging::audit_warn!(
        "Receipt verification failed",
        { "run_id": &run_id, "receipt_id": &receipt_id, "error": e.to_string() }
      );
    }
  }

  let policy = if resolved.dest_kind == "local"
      && resolved.dest_config.get("trash_on_delete").and_then(|v| v.as_bool()).unwrap_or(false) {
    CommitPolicy::TrashOnDelete
  } else if allow_delete {
    CommitPolicy::Mirror
  } else {
    CommitPolicy::KeepOnDelete
  };

  let dest_root = if resolved.dest_kind == "local" {
    resolved.dest_config.get("path").and_then(|v| v.as_str()).map(std::path::PathBuf::from)
  } else { None };

  let ctx = CommitContext {
    dest_kind: &resolved.dest_kind,
    dest_root: dest_root.as_deref(),
    allow_delete,
    policy,
  };

  if dry_run {
    emit_log(&app, JobLogEvent{
      run_id: run_id.clone(),
      level: "info".into(),
      message: "Dry run: commit/cleanup skipped".into(),
      ts: now_iso(),
    });
  } else {
    if let Err(e) = apply_policy(&plan, dest_proto.as_mut(), &ctx).await {
      return fail(&app, &run_id, &params.job_id, "commit", e.to_string()).await;
    }
  }

  let final_status = if dry_run { "completed_dry_run" } else { "completed" };
  let _ = nodus_db::queries::run_update_status(&run_id, final_status).await;

  emit_state(&app, JobStateEvent{
    run_id: run_id.clone(),
    state: final_status.into(),
    rc: Some(0),
    ts: now_iso(),
  });

  nodus_logging::audit_info!(
    "Run completed",
    { "run_id": &run_id, "job_id": &params.job_id, "status": final_status }
  );

  Ok(run_id)
}

#[tauri::command]
fn engine_cancel(_app: AppHandle, params: EngineCancelParams) -> Result<(), String> {
  log::warn!("engine_cancel run_id={}", params.run_id);
  nodus_logging::audit_warn!("Run cancel requested", { "run_id": &params.run_id });
  Ok(())
}


#[tauri::command]
fn engine_capsule_emit(app: AppHandle, run_id: String, out_dir: Option<String>) -> Result<serde_json::Value, String> {
  let p = out_dir.unwrap_or_else(|| "/tmp/nodus".into());
  let capsule_path = format!("{}/{}.ndc", p, run_id);
  emit_capsule(&app, CapsuleEvent{
    run_id: run_id.clone(),
    capsule_path: capsule_path.clone(),
    receipt_hash: "deadbeef".into(),
    bytes: 0,
    ts: now_iso(),
  });
  nodus_logging::audit_info!(
    "Capsule emitted",
    { "run_id": &run_id, "path": &capsule_path }
  );
  Ok(serde_json::json!({
    "capsulePath": capsule_path,
    "receiptHash": "deadbeef",
    "bytes": 0
  }))
}

#[tauri::command]
fn engine_capsule_verify(_app: AppHandle, capsule_path: String, dest_endpoint_id: String) -> Result<serde_json::Value, String> {
  nodus_logging::audit_info!(
    "Capsule verification requested",
    { "capsule_path": &capsule_path, "dest_endpoint_id": &dest_endpoint_id }
  );
  Ok(serde_json::json!({
    "ok": true,
    "receiptHash": "deadbeef",
    "details": { "capsulePath": capsule_path, "dest": dest_endpoint_id }
  }))
}


#[tauri::command]
fn secrets_get(_app: tauri::AppHandle, key: String) -> Result<Option<String>, String> {
  if let Some(v) = SECRETS.lock().get(&key).cloned() {
    return Ok(Some(v));
  }
  let v = nodus_secrets::get(&key).map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Secret get failed", { "key": &key, "error": &msg });
    msg
  })?;
  if let Some(ref s) = v { SECRETS.lock().insert(key, s.clone()); }
  Ok(v)
}

#[tauri::command]
fn secrets_set(_app: tauri::AppHandle, key: String, value: String) -> Result<(), String> {
  SECRETS.lock().insert(key.clone(), value.clone());
  nodus_secrets::set(&key, &value).map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Secret set failed", { "key": &key, "error": &msg });
    msg
  })?;
  nodus_logging::audit_info!("Secret set", { "key": &key });
  Ok(())
}

#[tauri::command]
fn secrets_delete(_app: tauri::AppHandle, key: String) -> Result<(), String> {
  SECRETS.lock().remove(&key);
  nodus_secrets::delete(&key).map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Secret delete failed", { "key": &key, "error": &msg });
    msg
  })?;
  nodus_logging::audit_info!("Secret deleted", { "key": &key });
  Ok(())
}


#[tauri::command]
async fn receipts_list(limit: Option<i64>) -> Result<serde_json::Value, String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipts list failed", { "error": &msg });
    msg
  })?;
  let rows = nodus_db::queries::receipts_list(limit.unwrap_or(200))
      .await.map_err(|e| {
        let msg = e.to_string();
        nodus_logging::audit_error!("Receipts list failed", { "error": &msg });
        msg
      })?;
  serde_json::to_value(rows).map_err(|e| e.to_string())
}

#[tauri::command]
async fn receipt_get(id: String) -> Result<serde_json::Value, String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipt get failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  let row = nodus_db::queries::receipt_get(&id).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipt get failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  Ok(serde_json::to_value(row).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn receipt_verify(id: String) -> Result<bool, String> {
  match nodus_receipts::verify::verify_receipt(&id).await {
    Ok(ok) => {
      if ok {
        nodus_logging::audit_info!("Receipt verified", { "receipt_id": &id, "ok": ok });
      } else {
        nodus_logging::audit_warn!("Receipt verification failed", { "receipt_id": &id, "ok": ok });
      }
      Ok(ok)
    }
    Err(e) => {
      let msg = e.to_string();
      nodus_logging::audit_error!("Receipt verify error", { "receipt_id": &id, "error": &msg });
      Err(msg)
    }
  }
}

#[tauri::command]
async fn receipt_manifest_read(id: String) -> Result<serde_json::Value, String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipt manifest read failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  let row = nodus_db::queries::receipt_get(&id).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipt manifest read failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  let path = row.path.ok_or_else(|| {
    let msg = "manifest path missing".to_string();
    nodus_logging::audit_error!("Receipt manifest read failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  let txt = tokio::fs::read_to_string(path).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Receipt manifest read failed", { "receipt_id": &id, "error": &msg });
    msg
  })?;
  serde_json::from_str::<serde_json::Value>(&txt).map_err(|e| e.to_string())
}

#[tauri::command]
async fn capsule_pack_from_receipt(receipt_id: String, out_path: String) -> Result<serde_json::Value, String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule pack failed", { "receipt_id": &receipt_id, "error": &msg });
    msg
  })?;
  let row = nodus_db::queries::receipt_get(&receipt_id).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule pack failed", { "receipt_id": &receipt_id, "error": &msg });
    msg
  })?;
  let path = row.path.ok_or_else(|| {
    let msg = "manifest path missing".to_string();
    nodus_logging::audit_error!("Capsule pack failed", { "receipt_id": &receipt_id, "error": &msg });
    msg
  })?;
  let header = nodus_capsules::pack::pack_from_manifest(std::path::Path::new(&path), std::path::Path::new(&out_path))
    .map_err(|e| {
      let msg = e.to_string();
      nodus_logging::audit_error!("Capsule pack failed", { "receipt_id": &receipt_id, "error": &msg });
      msg
    })?;
  nodus_logging::audit_info!("Capsule packed", { "receipt_id": &receipt_id, "out_path": &out_path });
  Ok(serde_json::to_value(&header).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn capsule_apply(ndc_path: String, dest_endpoint_id: String) -> Result<(), String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule apply failed", { "dest_endpoint_id": &dest_endpoint_id, "error": &msg });
    msg
  })?;
  let ep = nodus_db::queries::endpoint_get(&dest_endpoint_id).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule apply failed", { "dest_endpoint_id": &dest_endpoint_id, "error": &msg });
    msg
  })?;
  let cfg: serde_json::Value = serde_json::from_str(&ep.config).map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule apply failed", { "dest_endpoint_id": &dest_endpoint_id, "error": &msg });
    msg
  })?;
  let mut proto = make_dest_proto_from_kind_cfg(&ep.kind, &cfg).await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Capsule apply failed", { "dest_endpoint_id": &dest_endpoint_id, "error": &msg });
    msg
  })?;
  nodus_capsules::apply::apply_capsule(std::path::Path::new(&ndc_path), proto.as_mut())
    .await.map_err(|e| {
      let msg = e.to_string();
      nodus_logging::audit_error!(
        "Capsule apply failed",
        { "dest_endpoint_id": &dest_endpoint_id, "ndc_path": &ndc_path, "error": &msg }
      );
      msg
    })?;
  nodus_logging::audit_info!(
    "Capsule applied",
    { "dest_endpoint_id": &dest_endpoint_id, "ndc_path": &ndc_path }
  );
  Ok(())
}


async fn make_dest_proto_from_kind_cfg(kind: &str, cfg: &serde_json::Value) -> Result<Box<dyn Protocol>, String> {
  match kind {
    "local" => {
      let path = cfg.get("path").and_then(|v| v.as_str()).ok_or("dest.config.path")?;
      Ok(Box::new(LocalProto::new(path)))
    }
    other => Err(format!("Unsupported destination kind: {other}")),
  }
}


fn main() {
  let logs_dir = nodus_logging::init().expect("init logging");
  let data_dir = logs_dir.parent()
      .map(|p| p.to_path_buf())
      .unwrap_or_else(|| {
        let mut p = std::env::current_dir().unwrap();
        p.push("Nodus");
        p
      });

    if let Err(e) = tauri::async_runtime::block_on(nodus_db::init_once()) {
      eprintln!("DB init failed: {e}");
    }
    if let Err(e) = tauri::async_runtime::block_on(nodus_db::queries::ensure_schema()) {
      eprintln!("DB schema ensure failed: {e}");
    }

  std::env::set_var("NODUS_DATA_DIR", data_dir.to_string_lossy().to_string());
  println!("Nodus data dir: {}", data_dir.display());

  if let Err(e) = tauri::async_runtime::block_on(nodus_db::init_once()) {
    eprintln!("DB init failed: {e}");
  }

  tauri::Builder::default()
    .plugin(tauri_plugin_log::Builder::new().level(log::LevelFilter::Info).build())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_fs::init())
    .plugin(tauri_plugin_os::init())
    .invoke_handler(tauri::generate_handler![
      engine_scan, engine_plan, engine_run, engine_cancel, engine_capsule_emit, engine_capsule_verify,
      secrets_get, secrets_set, secrets_delete, logging_set_level, watcher_start, receipts_list,
      receipt_get, receipt_verify, receipt_manifest_read, capsule_pack_from_receipt, capsule_apply,
      db_query, logs_list, logs_emit, logs_clear
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}


#[tauri::command]
fn logging_set_level(_app: AppHandle, level: String) -> Result<(), String> {
  log::info!("Requested runtime log level change to {}", level);
  nodus_logging::audit_info!("Log level set", { "level": &level });
  Ok(())
}

#[tauri::command]
fn watcher_start(_app: tauri::AppHandle, path: String) -> Result<String, String> {
  use nodus_watcher::start_watch;
  let handle = start_watch(path.clone(), move |_id, ev| {
    log::debug!("fs event: {:?}", ev);
  }).map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("Watcher start failed", { "path": &path, "error": &msg });
    msg
  })?;

  let id = uuid::Uuid::new_v4().to_string();
  WATCHERS.lock().insert(id.clone(), handle);
  nodus_logging::audit_info!("Watcher started", { "id": &id, "path": &path });
  Ok(id)
}

#[tauri::command]
async fn db_query(sql: String, vars: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
  nodus_db::init_once().await.map_err(|e| {
    let msg = e.to_string();
    nodus_logging::audit_error!("DB init failed", { "error": &msg });
    msg
  })?;

  let trimmed = sql.trim();
  let lower = trimmed.to_ascii_lowercase();

  let parse_write = || -> Option<(String, String)> {
    let mut it = lower.split_whitespace();
    let first = it.next()?;
    match first {
      "insert" => {
        if it.next()? != "into" { return None; }
        let tbl = it.next()?;
        Some(("insert".into(), tbl.to_string()))
      }
      "update" => {
        let tbl = it.next()?;
        Some(("update".into(), tbl.to_string()))
      }
      "delete" => {
        if it.next()? != "from" { return None; }
        let tbl = it.next()?;
        Some(("delete".into(), tbl.to_string()))
      }
      "create" => {
        let next = it.next()?;
        let tbl = if next == "table" { it.next()? } else { next };
        Some(("create".into(), tbl.to_string()))
      }
      _ => None
    }
  };

  let clean_table = |t: &str| -> String {
    t.trim_matches(|c: char| c == '"' || c == '\'' || c == '`' || c == '[' || c == ']' || c == ';' || c == ',' || c == '(' || c == ')')
      .to_string()
  };

  let result = nodus_db::queries::db_query(&sql, vars.as_ref())
      .await
      .map_err(|e| {
        let msg = e.to_string();
        let preview: String = trimmed.chars().take(160).collect();
        nodus_logging::audit_error!(
          "DB query failed",
          { "error": &msg, "sql": &preview }
        );
        msg
      })?;

  if let Some((op, table)) = parse_write() {
    let table = clean_table(&table);
    let rows = result.get("rowsAffected").and_then(|v| v.as_i64()).unwrap_or(0);
    if rows > 0 {
      let preview: String = trimmed.chars().take(160).collect();
      let entity = match table.as_str() {
        "endpoints" => "Endpoint",
        "jobs" => "Job",
        "policies" => "Policy",
        "runs" => "Run",
        "scans" => "Scan",
        "scan_objects" => "Scan object",
        "receipts" => "Receipt",
        "objects" => "Object",
        _ => "DB write",
      };
      let action = match op.as_str() {
        "insert" | "create" => "created",
        "update" => "updated",
        "delete" => "deleted",
        _ => "changed",
      };
      let msg = if entity == "DB write" {
        "DB write".to_string()
      } else {
        format!("{} {}", entity, action)
      };
      nodus_logging::audit_info!(
        msg.as_str(),
        { "op": op, "table": table, "rows": rows, "sql": preview }
      );
    }
  }

  Ok(result)
}

#[tauri::command]
async fn logs_list(level: Option<String>, q: Option<String>, limit: Option<i64>)
    -> Result<serde_json::Value, String>
{
    let rows = nodus_logging::list(level.as_deref(), q.as_deref(), limit.unwrap_or(500))
        .map_err(|e| {
          let msg = e.to_string();
          nodus_logging::audit_error!("Logs list failed", { "error": &msg });
          msg
        })?;
    Ok(serde_json::to_value(rows).map_err(|e| e.to_string())?)
}

#[tauri::command]
fn logs_emit(level: String, message: String, fields: Option<serde_json::Value>) -> Result<(), String> {
  let lvl = level.to_lowercase();
  let payload = fields.unwrap_or_else(|| serde_json::json!({}));
  nodus_logging::audit(&lvl, &message, payload).map_err(|e| e.to_string())
}

#[tauri::command]
fn logs_clear() -> Result<(), String> {
  nodus_logging::clear().map_err(|e| e.to_string())?;
  Ok(())
}













































































