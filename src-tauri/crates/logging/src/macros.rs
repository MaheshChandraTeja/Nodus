


#[macro_export]
macro_rules! audit_info {
    ($msg:expr) => {{
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::INFO, $msg, None);
        tauri::async_runtime::spawn(f);
    }};
    ($msg:expr, { $($k:literal : $v:expr),+ $(,)? }) => {{
        let ctx = serde_json::json!({ $($k : $v),+ });
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::INFO, $msg, Some(ctx));
        tauri::async_runtime::spawn(f);
    }};
}

#[macro_export]
macro_rules! audit_warn {
    ($msg:expr) => {{
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::WARN, $msg, None);
        tauri::async_runtime::spawn(f);
    }};
    ($msg:expr, { $($k:literal : $v:expr),+ $(,)? }) => {{
        let ctx = serde_json::json!({ $($k : $v),+ });
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::WARN, $msg, Some(ctx));
        tauri::async_runtime::spawn(f);
    }};
}

#[macro_export]
macro_rules! audit_error {
    ($msg:expr) => {{
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::ERROR, $msg, None);
        tauri::async_runtime::spawn(f);
    }};
    ($msg:expr, { $($k:literal : $v:expr),+ $(,)? }) => {{
        let ctx = serde_json::json!({ $($k : $v),+ });
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::ERROR, $msg, Some(ctx));
        tauri::async_runtime::spawn(f);
    }};
}

#[macro_export]
macro_rules! audit_debug {
    ($msg:expr) => {{
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::DEBUG, $msg, None);
        tauri::async_runtime::spawn(f);
    }};
    ($msg:expr, { $($k:literal : $v:expr),+ $(,)? }) => {{
        let ctx = serde_json::json!({ $($k : $v),+ });
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::DEBUG, $msg, Some(ctx));
        tauri::async_runtime::spawn(f);
    }};
}

#[macro_export]
macro_rules! audit_trace {
    ($msg:expr) => {{
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::TRACE, $msg, None);
        tauri::async_runtime::spawn(f);
    }};
    ($msg:expr, { $($k:literal : $v:expr),+ $(,)? }) => {{
        let ctx = serde_json::json!({ $($k : $v),+ });
        let f = $crate::sinks::audit($crate::sinks::AuditLevel::TRACE, $msg, Some(ctx));
        tauri::async_runtime::spawn(f);
    }};
}

