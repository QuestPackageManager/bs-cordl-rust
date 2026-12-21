use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameCoreSceneSetup")]
cordl_type! {
    #[il2cpp("", "GameCoreSceneSetup", feature = "GameCoreSceneSetup")]
    class GameCoreSceneSetup: crate::Zenject::MonoInstaller {
        fields {
            pub _screenCaptureAfterDelayPrefab: __il::Gc<crate::GlobalNamespace::ScreenCaptureAfterDelay>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        consts {
            kPauseButtonPressDuration: f32 = 0.75f32;
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            virtual(9) fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
