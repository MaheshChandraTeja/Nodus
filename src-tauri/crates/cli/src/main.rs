use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, Args};
use indicatif::{ProgressBar, ProgressStyle};
use serde_json::json;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let _ = nodus_logging::init_logging();

    let cli = Cli::parse();
    match cli.command {
        Command::Endpoints(cmd) => endpoints(cmd).await,
        Command::Jobs(cmd) => jobs(cmd).await,
        Command::Receipts(cmd) => receipts(cmd).await,
        Command::Capsules(cmd) => capsules(cmd).await,
    }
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
    dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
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

#[derive(Parser, Debug)]
#[command(name = "nodus-cli", version, about = "Nodus headless CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    
    Endpoints(EndpointsCmd),
    
    Jobs(JobsCmd),
    
    Receipts(ReceiptsCmd),
    
    Capsules(CapsulesCmd),
}



#[derive(Subcommand, Debug)]
enum EndpointsSub {
    
    List,
    
    Add(EndpointAddArgs),
}

#[derive(Args, Debug)]
struct EndpointAddArgs {
    
    #[arg(long)]
    name: String,
    
    #[arg(long)]
    kind: String,
    
    #[arg(long)]
    config: String,
    
    #[arg(long)]
    description: Option<String>,
}

#[derive(Args, Debug)]
struct EndpointsCmd {
    #[command(subcommand)]
    sub: EndpointsSub,
}

async fn endpoints(cmd: EndpointsCmd) -> Result<()> {
    nodus_db::init_once().await?;
    match cmd.sub {
        EndpointsSub::List => {
            let rows: Vec<serde_json::Value> = nodus_db::query_all(
                r#"SELECT id, name, kind, description, updated_at FROM endpoints ORDER BY updated_at DESC"#,
                &[]).await?;
            println!("{}", serde_json::to_string_pretty(&rows)?);
        }
        EndpointsSub::Add(args) => {
            let cfg: serde_json::Value = serde_json::from_str(&args.config)
                .map_err(|e| anyhow!("invalid --config JSON: {e}"))?;
            let created: Option<serde_json::Value> = nodus_db::query_one(
                r#"CREATE endpoints CONTENT { name: $name, kind: $kind, description: $desc, config: $cfg } RETURN *"#,
                &[("name", &args.name), ("kind", &args.kind), ("desc", &args.description), ("cfg", &cfg)]
            ).await?;
            println!("{}", serde_json::to_string_pretty(&created)?);
        }
    }
    Ok(())
}



#[derive(Subcommand, Debug)]
enum JobsSub {
    
    Run(JobRunArgs),
}

#[derive(Args, Debug)]
struct JobRunArgs {
    
    #[arg(long = "job")]
    job_id: String,
    
    #[arg(long = "capsule")]
    capsule_out: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct JobsCmd {
    #[command(subcommand)]
    sub: JobsSub,
}

async fn jobs(cmd: JobsCmd) -> Result<()> {
    match cmd.sub {
        JobsSub::Run(args) => run_job(args).await,
    }
}

async fn run_job(args: JobRunArgs) -> Result<()> {
    use nodus_engine::stages::{plan::build_plan_for_job, transfer::execute_transfer, verify::verify_and_record, commit::{apply_policy, CommitPolicy, CommitContext}};
    use nodus_protocols::Protocol;

    nodus_db::init_once().await?;

    
    let rows: Vec<serde_json::Value> = nodus_db::query_all(r#"
        SELECT 
          (SELECT e.config.path FROM endpoints e WHERE e.id = j.source AND e.kind = "local")[0].path AS src,
          (SELECT { kind: e.kind, config: e.config } FROM endpoints e WHERE e.id = j.destination)[0] AS dest
        FROM $id AS j
        LIMIT 1
      "#, &[("id", &args.job_id)]).await?;
    let row = rows.get(0).ok_or_else(|| anyhow!("job endpoints not found"))?;
    let src_root = std::path::PathBuf::from(row.get("src").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing local source path"))?);
    let dest = row.get("dest").cloned().ok_or_else(|| anyhow!("missing destination endpoint"))?;

    let run_id = Uuid::new_v4().to_string();
    let pb = progress("Running job");

    
    let mut dest_proto = make_dest_proto(&dest).await?;

    
    let (plan, allow_delete) = build_plan_for_job(&args.job_id, &src_root).await?;
    pb.set_message(format!("Plan: {} ops, {} bytes", plan.files_total, plan.bytes_total));

    
    let transfer = execute_transfer(&plan, &src_root, dest_proto.as_mut(), 8*1024*1024, allow_delete).await?;
    pb.set_message(format!("Transferred {} files ({:.2} MB)", transfer.files.len(), transfer.bytes_moved as f64 / 1_048_576.0));

    
    let _ver = verify_and_record(&args.job_id, &run_id, &transfer).await?;
    pb.set_message("Verified & recorded receipt");

    
    let policy_json = dest.get("config").cloned().unwrap_or(json!({}));
    let manifest = nodus_receipts::record::TransferManifest {
        version: 1,
        job_id: args.job_id.clone(),
        run_id: run_id.clone(),
        src_root: src_root.to_string_lossy().to_string(),
        dst_kind: dest.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
        created_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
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
    let (manifest_path, merkle_root, manifest_hash, _receipt_id) = nodus_receipts::save_manifest_and_receipt(&manifest).await?;
    pb.set_message(format!("Receipt: {}", &merkle_root[..16]));

    
    let policy = if dest.get("kind").and_then(|v| v.as_str()) == Some("local")
        && dest.get("config").and_then(|c| c.get("trash_on_delete")).and_then(|v| v.as_bool()).unwrap_or(false)
    {
        CommitPolicy::TrashOnDelete
    } else if allow_delete {
        CommitPolicy::Mirror
    } else {
        CommitPolicy::KeepOnDelete
    };

    let dest_kind = dest.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
    let dest_root = if dest_kind == "local" {
        dest.get("config").and_then(|c| c.get("path")).and_then(|v| v.as_str()).map(std::path::PathBuf::from)
    } else { None };
    let ctx = CommitContext {
        dest_kind: &dest_kind,
        dest_root: dest_root.as_deref(),
        allow_delete,
        policy,
    };
    nodus_engine::stages::commit::apply_policy(&plan, dest_proto.as_mut(), &ctx).await?;
    pb.finish_with_message("Completed");

    println!("{}", serde_json::to_string_pretty(&json!({
        "run_id": run_id,
        "receipt_merkle_root": merkle_root,
        "manifest_hash": manifest_hash,
        "manifest_path": manifest_path,
        "files_moved": transfer.files.len(),
        "bytes_moved": transfer.bytes_moved
    }))?);

    
    if let Some(out) = args.capsule_out {
        let header = nodus_capsules::pack::pack_from_manifest(&manifest_path, &out)?;
        println!("{}", serde_json::to_string_pretty(&json!({
            "capsule": out,
            "header": header
        }))?);
    }

    Ok(())
}



#[derive(Subcommand, Debug)]
enum ReceiptsSub {
    
    Verify(ReceiptVerifyArgs),
}

#[derive(Args, Debug)]
struct ReceiptVerifyArgs {
    
    file: PathBuf,
}

#[derive(Args, Debug)]
struct ReceiptsCmd {
    #[command(subcommand)]
    sub: ReceiptsSub,
}

async fn receipts(cmd: ReceiptsCmd) -> Result<()> {
    match cmd.sub {
        ReceiptsSub::Verify(args) => verify_receipt_file(args).await,
    }
}

async fn verify_receipt_file(args: ReceiptVerifyArgs) -> Result<()> {
    let path = args.file;
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

    if ext == "ndc" {
        
        use std::{fs::File, io::Read};
        use tar::Archive;
        use zstd::stream::read::Decoder as ZstdDecoder;

        let file = File::open(&path)?;
        let z = ZstdDecoder::new(file)?;
        let mut ar = Archive::new(z);

        let (mut header, mut manifest): (Option<serde_json::Value>, Option<serde_json::Value>) = (None, None);
        for e in ar.entries()? {
            let mut e = e?;
            let p = e.path()?.into_owned();
            if p.as_os_str() == "header.json" {
                let mut s = String::new(); e.read_to_string(&mut s)?; header = serde_json::from_str(&s).ok();
            } else if p.as_os_str() == "manifest.json" {
                let mut s = String::new(); e.read_to_string(&mut s)?; manifest = serde_json::from_str(&s).ok();
            }
        }
        let header = header.ok_or_else(|| anyhow!("capsule missing header.json"))?;
        let manifest = manifest.ok_or_else(|| anyhow!("capsule missing manifest.json"))?;
        let expect_mh = header.get("manifest_hash").and_then(|v| v.as_str()).unwrap_or_default().to_string();

        let mbytes = serde_json::to_vec_pretty(&manifest)?;
        let got_mh = nodus_crypto::checksum::blake3_bytes_hex(&mbytes);

        
        let mut leaves = Vec::<String>::new();
        if let Some(files) = manifest.get("files").and_then(|v| v.as_array()) {
            for f in files {
                if let Some(ch) = f.get("chunks").and_then(|v| v.as_array()) {
                    for c in ch {
                        if let Some(h) = c.get("hash").and_then(|v| v.as_str()) {
                            leaves.push(h.to_string());
                        }
                    }
                }
            }
        }
        let got_root = nodus_crypto::merkle::merkle_root_hex(leaves);

        println!("{}", serde_json::to_string_pretty(&json!({
            "file": path,
            "ok": got_mh == expect_mh,
            "manifest_hash_expected": expect_mh,
            "manifest_hash_computed": got_mh,
            "merkle_root": got_root
        }))?);
    } else {
        
        let txt = tokio::fs::read(&path).await?;
        let v: serde_json::Value = serde_json::from_slice(&txt)?;
        let mh = nodus_crypto::checksum::blake3_bytes_hex(&txt);

        let mut leaves = Vec::<String>::new();
        if let Some(files) = v.get("files").and_then(|v| v.as_array()) {
            for f in files {
                if let Some(ch) = f.get("chunks").and_then(|v| v.as_array()) {
                    for c in ch {
                        if let Some(h) = c.get("hash").and_then(|v| v.as_str()) {
                            leaves.push(h.to_string());
                        }
                    }
                }
            }
        }
        let root = nodus_crypto::merkle::merkle_root_hex(leaves);

        println!("{}", serde_json::to_string_pretty(&json!({
            "file": path,
            "manifest_hash": mh,
            "merkle_root": root
        }))?);
    }

    Ok(())
}



#[derive(Subcommand, Debug)]
enum CapsulesSub {
    
    Apply(CapsuleApplyArgs),
}

#[derive(Args, Debug)]
struct CapsuleApplyArgs {
    
    file: PathBuf,
    
    #[arg(long = "endpoint")]
    endpoint_id: String,
}

#[derive(Args, Debug)]
struct CapsulesCmd {
    #[command(subcommand)]
    sub: CapsulesSub,
}

async fn capsules(cmd: CapsulesCmd) -> Result<()> {
    match cmd.sub {
        CapsulesSub::Apply(args) => apply_capsule_cmd(args).await,
    }
}

async fn apply_capsule_cmd(args: CapsuleApplyArgs) -> Result<()> {
    nodus_db::init_once().await?;
    
    let row: Option<serde_json::Value> = nodus_db::query_one(
        r#"SELECT { kind: kind, config: config } AS dest FROM $id"#,
        &[("id", args.endpoint_id.as_str())]
    ).await?;
    let dest = row.and_then(|r| r.get("dest").cloned()).ok_or_else(|| anyhow!("endpoint not found"))?;
    let mut proto = make_dest_proto(&dest).await?;
    nodus_capsules::apply::apply_capsule(&args.file, proto.as_mut()).await?;
    println!("{}", serde_json::to_string_pretty(&json!({
        "applied": args.file,
        "endpoint": args.endpoint_id
    }))?);
    Ok(())
}



use nodus_protocols::Protocol;



async fn make_dest_proto(dest_row: &serde_json::Value) -> Result<Box<dyn Protocol>> {
    use nodus_protocols::local::Local as LocalProto;
    use nodus_cloud::{S3Proto, GcsProto, AzureBlobProto, DropboxProto, GDriveProto};

    let kind = dest_row.get("kind").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("dest.kind"))?;
    let cfg  = dest_row.get("config").ok_or_else(|| anyhow!("dest.config"))?;

    match kind {
        "local" => {
            let path = cfg.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("dest.config.path"))?;
            Ok(Box::new(LocalProto::new(path)))
        }
        "s3" => {
            let bucket = strf(cfg, "bucket")?;
            let region = cfg.get("region").and_then(|v| v.as_str()).unwrap_or("us-east-1").to_string();
            let ak_ref = cfg.get("access_key_ref").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let sk_ref = cfg.get("secret_key_ref").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let endpoint = cfg.get("endpoint_url").and_then(|v| v.as_str());
            let prefix = cfg.get("prefix").and_then(|v| v.as_str());
            let path_style = cfg.get("path_style").and_then(|v| v.as_bool()).unwrap_or(true);
            let ak = nodus_secrets::get(&ak_ref)?.unwrap_or_default();
            let sk = nodus_secrets::get(&sk_ref)?.unwrap_or_default();
            let p = S3Proto::new(nodus_cloud::s3::S3Config {
                bucket: &bucket, region: &region, access_key: &ak, secret_key: &sk,
                endpoint, prefix, path_style
            }).await?;
            Ok(Box::new(p))
        }
        "gcs" => {
            let bucket = strf(cfg, "bucket")?;
            let sa_ref = strf(cfg, "sa_json_ref")?;
            let prefix = cfg.get("prefix").and_then(|v| v.as_str());
            let sa = nodus_secrets::get(&sa_ref)?.ok_or_else(|| anyhow!("secret not found: {}", sa_ref))?;
            let p = nodus_cloud::GcsProto::new(&bucket, &sa, prefix).await?;
            Ok(Box::new(p))
        }
        "azure_blob" => {
            let container = strf(cfg, "container")?;
            let account = strf(cfg, "account")?;
            let sas_ref = strf(cfg, "sas_token_ref")?;
            let prefix = cfg.get("prefix").and_then(|v| v.as_str());
            let sas = nodus_secrets::get(&sas_ref)?.ok_or_else(|| anyhow!("secret not found: {}", sas_ref))?;
            let p = nodus_cloud::AzureBlobProto::new_with_sas(&account, &container, &sas, prefix)?;
            Ok(Box::new(p))
        }
        "dropbox" => {
            let token_ref = strf(cfg, "access_token_ref")?;
            let root = cfg.get("root").and_then(|v| v.as_str());
            let token = nodus_secrets::get(&token_ref)?.ok_or_else(|| anyhow!("secret not found: {}", token_ref))?;
            Ok(Box::new(nodus_cloud::DropboxProto::new(&token, root)))
        }
        "gdrive" => {
            let token_ref = strf(cfg, "token_ref")?;
            let token = nodus_secrets::get(&token_ref)?.ok_or_else(|| anyhow!("secret not found: {}", token_ref))?;
            Ok(Box::new(nodus_cloud::GDriveProto::new(&token)))
        }
        other => Err(anyhow!("Unsupported destination kind: {other}")),
    }
}

fn strf(cfg: &serde_json::Value, key: &str) -> Result<String> {
    Ok(cfg.get(key).and_then(|v| v.as_str()).ok_or_else(|| anyhow!("missing field: {key}"))?.to_string())
}



fn progress(msg: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::with_template("{spinner} {wide_msg}") .unwrap());
    pb.enable_steady_tick(std::time::Duration::from_millis(120));
    pb.set_message(msg.to_string());
    pb
}

