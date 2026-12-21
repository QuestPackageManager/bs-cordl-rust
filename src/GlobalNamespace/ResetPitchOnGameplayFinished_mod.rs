use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResetPitchOnGameplayFinished")]
cordl_type! {
    #[il2cpp("", "ResetPitchOnGameplayFinished", feature = "ResetPitchOnGameplayFinished")]
    class ResetPitchOnGameplayFinished: __il::Il2CppObject {
        fields {
            pub _gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
        }
        methods {
            virtual(1) fn Finalize();
            inst fn HandleAnyGameplayLevelDidFinish();
            ctor fn New(gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>, audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>);
            inst fn _ctor(gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>, audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>) = ".ctor";
        }
    }
}
