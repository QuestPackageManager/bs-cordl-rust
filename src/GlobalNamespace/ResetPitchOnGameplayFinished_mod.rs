use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResetPitchOnGameplayFinished")]
cordl_type! {
    #[il2cpp("", "ResetPitchOnGameplayFinished", feature = "ResetPitchOnGameplayFinished")]
    class ResetPitchOnGameplayFinished: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleAnyGameplayLevelDidFinish();
            ctor fn New(gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>, audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>);
            inst fn _ctor(gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>, audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>) = ".ctor";
        }
    }
}
