pub mod clock_manager;
pub mod display_service;

#[cfg(test)]
mod tests {
    use display_service::DisplayService;

    use super::*;
    use crate::domain::*;

    #[test]
    fn test_display_service_initialization() {
        let display_service = DisplayService::new();
        assert!(display_service.is_initialized());
    }

    #[test]
    fn test_display_service_rendering() {
        let display_service = DisplayService::new();
        display_service.render_content("Hello, Ferris RGB!");
    }
}
