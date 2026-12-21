use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelExtensions", feature = "BeatmapLevelExtensions")]
    class BeatmapLevelExtensions: __il::Il2CppObject {
        methods {
            static fn CreateColorScheme(idx: i32, colorSchemes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO_ColorScheme>>>) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            static fn ToCensoredRuntime(beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>, coverSprite: __il::Gc<crate::UnityEngine::Sprite>, censoredLocalizedSongName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            static fn ToRuntime(beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
        }
    }
}
