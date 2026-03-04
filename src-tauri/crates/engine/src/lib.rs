pub mod errors;
pub mod scan;
pub mod diff;
pub mod policies;
pub mod scheduler;
pub mod journal;
pub mod stages;

pub use scan::{scan_local_root, InventoryItem, ScanProgress};
pub use diff::{Plan, PlanOp, diff_against_db};
pub use policies::{EffectivePolicy, load_policy_for_job};
pub use scheduler::{Scheduler, ScheduleMsg};
pub use journal::{RunJournal};

pub use stages::plan::{build_plan_for_job};
pub use stages::transfer::{TransferOutcome};
pub use stages::verify::{VerifyOutcome};