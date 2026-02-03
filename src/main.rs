mod svn_backend;

use svn_backend::SvnBackend;
use std::rc::Rc;
use std::cell::RefCell;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = SvnInterface::new()?;
    let backend = Rc::new(RefCell::new(SvnBackend::new()));

    // Clone references for closures
    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_status(move || {
        let result = backend_clone.borrow().status();
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_update(move || {
        let result = backend_clone.borrow().update();
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_commit(move |message| {
        let result = backend_clone.borrow().commit(&message.to_string());
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_add(move |file| {
        let result = backend_clone.borrow().add(&file.to_string());
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_diff(move || {
        let result = backend_clone.borrow().diff();
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_log(move || {
        let result = backend_clone.borrow().log();
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_info(move || {
        let result = backend_clone.borrow().info();
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    let backend_clone = backend.clone();
    ui.on_execute_checkout(move |url, path| {
        let result = backend_clone.borrow().checkout(&url.to_string(), &path.to_string());
        update_output(&ui_weak, result);
    });

    let ui_weak = ui.as_weak();
    ui.on_clear_output(move || {
        let ui = ui_weak.upgrade().unwrap();
        ui.set_output_text("".into());
    });

    ui.run()
}

fn update_output(ui_weak: &slint::Weak<SvnInterface>, result: Result<String, String>) {
    let ui = ui_weak.upgrade().unwrap();
    let current_output = ui.get_output_text();
    
    let new_line = match result {
        Ok(output) => format!("✅ {}\n", output),
        Err(error) => format!("❌ {}\n", error),
    };
    
    let updated_output = format!("{}{}\n{}", 
        current_output,
        "─".repeat(50),
        new_line
    );
    
    ui.set_output_text(updated_output.into());
}