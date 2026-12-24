use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EffectPoolsManualInstaller")]
cordl_type! {
    #[il2cpp("", "EffectPoolsManualInstaller", feature = "EffectPoolsManualInstaller")]
    class EffectPoolsManualInstaller: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _flyingTextEffectPrefab: __il::Gc<crate::GlobalNamespace::FlyingTextEffect>,
            pub _flyingScoreEffectPrefab: __il::Gc<crate::GlobalNamespace::FlyingScoreEffect>,
            pub _beatEffectPrefab: __il::Gc<crate::GlobalNamespace::BeatEffect>,
            pub _shortBeatEffectPrefab: __il::Gc<crate::GlobalNamespace::BeatEffect>,
            pub _noteCutSoundEffectPrefab: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>,
            pub _bombCutSoundEffectPrefab: __il::Gc<crate::GlobalNamespace::BombCutSoundEffect>,
            pub _flyingSpriteEffectPrefab: __il::Gc<crate::GlobalNamespace::FlyingSpriteEffect>,
        }
        methods {
            inst fn ManualInstallBindings(container: __il::Gc<crate::Zenject::DiContainer>, shortBeatEffect: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
