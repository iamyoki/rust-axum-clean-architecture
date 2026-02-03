use tracing_subscriber::fmt::time::FormatTime;

pub struct LocalTimer;
impl FormatTime for LocalTimer {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> std::fmt::Result {
        let now = chrono::Local::now();
        write!(w, "{}", now.format("%H:%M:%S"))
        // write!(w, "{}", now.format("%H:%M:%S%.3f"))
    }
}
