use serde::Serialize;
use tokio::sync::mpsc::{UnboundedSender, UnboundedReceiver, unbounded_channel};

#[derive(Debug, Clone, Serialize)]
pub enum ScheduleMsg {
    QueueJob { job_id: String },
    CancelRun { run_id: String },
}

pub struct Scheduler {
    tx: UnboundedSender<ScheduleMsg>,
}

impl Scheduler {
    pub fn new(_handler: fn(ScheduleMsg)) -> (Self, UnboundedReceiver<ScheduleMsg>) {
        let (tx, rx) = unbounded_channel::<ScheduleMsg>();
        
        (Self { tx }, rx)
    }
    pub fn queue_job(&self, job_id: &str) {
        let _ = self.tx.send(ScheduleMsg::QueueJob { job_id: job_id.to_string() });
    }
    pub fn cancel_run(&self, run_id: &str) {
        let _ = self.tx.send(ScheduleMsg::CancelRun { run_id: run_id.to_string() });
    }
}

