//! Native motion duration tokens from PRD §17.
//!
//! These are design values only. They do not animate a component or override
//! an application's reduced-motion preference.

use std::time::Duration;

/// No transition.
pub const INSTANT: Duration = Duration::ZERO;
/// Fast transition (100 ms).
pub const FAST: Duration = Duration::from_millis(100);
/// Standard transition (160 ms).
pub const NORMAL: Duration = Duration::from_millis(160);
/// Moderate transition (200 ms).
pub const MODERATE: Duration = Duration::from_millis(200);
/// Slow transition (240 ms).
pub const SLOW: Duration = Duration::from_millis(240);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_scale_matches_prd() {
        assert_eq!(
            [INSTANT, FAST, NORMAL, MODERATE, SLOW].map(|duration| duration.as_millis()),
            [0, 100, 160, 200, 240],
        );
    }
}
