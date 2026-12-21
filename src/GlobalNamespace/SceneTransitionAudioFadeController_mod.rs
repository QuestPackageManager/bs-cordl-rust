use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneTransitionAudioFadeController")]
cordl_type! {
    #[il2cpp("", "SceneTransitionAudioFadeController", feature = "SceneTransitionAudioFadeController")]
    class SceneTransitionAudioFadeController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        consts {
            kTransitionFadeInDuration: f32 = 0.1f32;
            kTransitionFadeOutMinDuration: f32 = 0.2f32;
        }
        methods {
            inst fn Dispose();
            inst fn HandleTransitionDidFinish(transitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, transitionSetupDataSo: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, diContainer: __il::Gc<crate::Zenject::DiContainer>);
            inst fn HandleTransitionDidStart(transitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, duration: f32);
            inst fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
