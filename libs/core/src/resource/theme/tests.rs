use std::path::PathBuf;

use crate::{
    error::Result,
    resource::{SluResource, Theme},
};

#[tokio::test]
async fn test_compatibility_with_older_schemas() -> Result<()> {
    Theme::load(&PathBuf::from("./mocks/themes/v2.3.0.yml"))
        .await
        .map_err(|e| format!("v2.3.0: {e}"))?;
    Theme::load(&PathBuf::from("./mocks/themes/v2.3.12.yml"))
        .await
        .map_err(|e| format!("v2.3.12: {e}"))?;
    Ok(())
}

#[tokio::test]
async fn loads_bundled_omarchy_theme() -> Result<()> {
    let theme = Theme::load(&PathBuf::from("../../src/static/themes/omarchy")).await?;
    let shared = theme.shared_styles.unwrap_or_default();
    assert!(shared.contains("--color-gray-50"));
    assert_eq!(theme.styles.len(), 5);
    assert!(theme.styles.values().all(|css| !css.trim().is_empty()));
    Ok(())
}
