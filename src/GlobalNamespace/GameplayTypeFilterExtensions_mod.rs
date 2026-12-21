use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayTypeFilterExtensions")]
cordl_type! {
    #[il2cpp("", "GameplayTypeFilterExtensions", feature = "GameplayTypeFilterExtensions")]
    class GameplayTypeFilterExtensions: __il::Il2CppObject {
        methods {
            static fn ContainsGameplayType(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, gameplayType: crate::GlobalNamespace::GameplayType) -> bool;
            static fn LevelsWithGameplayType(levels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, gameplayType: crate::GlobalNamespace::GameplayType) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            static fn PacksWithGameplayType(packs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>, gameplayType: crate::GlobalNamespace::GameplayType) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>;
        }
    }
}
