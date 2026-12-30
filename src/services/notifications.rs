/// Best-effort native Windows Action Center toast notifications (zero console flash).
pub fn show_system_notification(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    std::thread::spawn(move || {
        let _ = notify_rust::Notification::new()
            .summary(&title)
            .body(&body)
            .appname("Resona")
            .show();
    });
}
