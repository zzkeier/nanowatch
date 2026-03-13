use notify::event::ModifyKind;
use notify::{
    Config,Event,EventKind,RecommendedWatcher,RecursiveMode,Result, Watcher, event,
};
use std::path::Path;
use std::time::Duration;

fn main() -> Result<()>{
    let path_to_watch= "/home/z/Projects/test";
    let mut watcher: RecommendedWatcher = RecommendedWatcher::new(
        move |res:Result<Event>|{
            match res {
                Ok(event) => {
                    //println!("收到事件：{:?}",event);

                    match event.kind {
                        EventKind::Create(_) =>{
                            println!("创建：{:?}",event.paths)
                        }
                        EventKind::Modify(ModifyKind::Name(_)) =>{
                            match event.paths.as_slice() {
                                [old_path,new_path]=>{
                                    println!("重命名：{:?} -> {:?}",old_path,new_path)
                                }
                                [single]=>{
                                    println!("名字变化（单路径）: {:?}", single)
                                }
                                _ => {
                                    println!("名字变化（未知形式）: {:?}", event.paths)
                                }
                            }
                        }
                        EventKind::Modify(_) => {
                            println!("修改: {:?}", event.paths);
                        }
                        EventKind::Remove(_) =>{
                            println!("删除：{:?}",event.paths)
                        }
                        _=> {
                            //println!("👉 其他事件类型: {:?}", event.kind);
                        }
                    }
                }
                Err(e) => {
                    println!("监控错误:{:?}",e);
                }
            }
        },Config::default()
            .with_poll_interval(Duration::from_secs(2))
    )?;
    watcher.watch(Path::new(path_to_watch),RecursiveMode::Recursive)?;
    println!("监控：{path_to_watch}");

    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}
