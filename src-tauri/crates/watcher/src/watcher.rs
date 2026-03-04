use notify::{
    RecommendedWatcher, RecursiveMode, Result as NotifyResult, Watcher, Event, EventKind,
    event::ModifyKind,
};
use std::path::Path;

pub struct WatchHandle {
    _watcher: RecommendedWatcher,
    
}

pub fn start_watch<F>(root: impl AsRef<Path>, mut on_event: F) -> anyhow::Result<WatchHandle>
where
    F: FnMut(&str, &Path) + Send + 'static,
{
    
    let mut watcher = RecommendedWatcher::new(
        move |res: NotifyResult<Event>| {
            match res {
                Ok(event) => {
                    match event.kind {
                        
                        EventKind::Create(_) => {
                            for p in &event.paths {
                                on_event("create", p);
                            }
                        }
                        
                        EventKind::Remove(_) => {
                            for p in &event.paths {
                                on_event("remove", p);
                            }
                        }
                        
                        EventKind::Modify(ModifyKind::Name(_)) => {
                            
                            
                            match &event.paths[..] {
                                [from, to] => {
                                    on_event("rename_from", from);
                                    on_event("rename_to", to);
                                }
                                [single] => {
                                    
                                    on_event("rename", single);
                                }
                                _ => {  }
                            }
                        }
                        
                        EventKind::Modify(_) => {
                            for p in &event.paths {
                                on_event("modify", p);
                            }
                        }
                        _ => {  }
                    }
                }
                Err(err) => {
                    
                    eprintln!("watch error: {err}");
                }
            }
        },
        notify::Config::default(),
    )?;

    watcher.watch(root.as_ref(), RecursiveMode::Recursive)?;

    Ok(WatchHandle {
        _watcher: watcher,
    })
}

