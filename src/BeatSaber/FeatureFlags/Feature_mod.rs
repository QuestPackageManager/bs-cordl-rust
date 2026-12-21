use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+Feature")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "Feature")]
    enum Feature: i32 {
        BlockLevelAnalytics = 0i32,
        GameplayAnalytics = 1i32,
        SettingsAnalytics = 2i32,
    }
}
