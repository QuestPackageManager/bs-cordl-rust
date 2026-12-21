use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelGameplaySetupData")]
cordl_type! {
    #[il2cpp("", "LevelGameplaySetupData", feature = "LevelGameplaySetupData")]
    class LevelGameplaySetupData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelGameplaySetupData,
        }
        fields {
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
        methods {
            inst fn ClearGameplaySetupData();
            ctor fn New_0();
            ctor fn New_ByRef_GameplayModifiers1(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetBeatmapKey(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn SetGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ByRef_GameplayModifiers1(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) = ".ctor";
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
        }
    }
}
