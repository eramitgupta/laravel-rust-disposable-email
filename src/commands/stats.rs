use laravel::console::{Console, command};

use crate::support::Stats;

/// Show disposable email package domain and cache stats.
#[command("disposable:stats")]
pub async fn disposable_stats(console: &mut Console) -> laravel::Result<()> {
    console.table(["Metric", "Value"], Stats::new().rows().await?);

    Ok(())
}
