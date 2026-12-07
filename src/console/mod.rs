mod messaging;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("redoaali:digest").hourly();
    schedule.command("redoaali:relay").every_ten_seconds();
    schedule.command("redoaali:work").every_ten_seconds();
    schedule.command("redoaali:monitor").every_minute();
}
