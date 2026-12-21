use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderUtils")]
cordl_type! {
    #[il2cpp("", "BeatmapDataLoaderUtils", feature = "BeatmapDataLoaderUtils")]
    class BeatmapDataLoaderUtils: __il::Il2CppObject {
        methods {
            static fn GetEnvironmentKeywords(environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion) -> __il::Gc<crate::GlobalNamespace::EnvironmentKeywords>;
            static fn GetEnvironmentLightGroups(environmentInfo: __il::Gc<crate::GlobalNamespace::IEnvironmentInfo>) -> __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>;
        }
    }
}
