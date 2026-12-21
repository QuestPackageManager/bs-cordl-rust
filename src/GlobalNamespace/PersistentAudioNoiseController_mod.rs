use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PersistentAudioNoiseController")]
cordl_type! {
    #[il2cpp("", "PersistentAudioNoiseController", feature = "PersistentAudioNoiseController")]
    class PersistentAudioNoiseController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _shaderWarmupScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupScenesTransitionSetupDataSO>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _wasStarted: bool,
        }
        methods {
            inst fn HandleTransitionDidFinish(transitionType: crate::GlobalNamespace::GameScenesManager_SceneTransitionType, transitionSetupDataSo: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupDataSO>, diContainer: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnResetAudioEvent();
            inst fn OnValidate();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
