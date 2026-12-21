use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatEffectSpawner")]
cordl_type! {
    #[il2cpp("", "BeatEffectSpawner", feature = "BeatEffectSpawner")]
    class BeatEffectSpawner: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::IBeatEffectDidFinishEvent,
        }
        fields {
            pub _effectDuration: f32,
            pub _bombColorEffect: crate::UnityEngine::Color,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::BeatEffectSpawner_InitData>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _songController: __il::Gc<crate::GlobalNamespace::SongController>,
            pub _beatEffectPoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::BeatEffect>>>,
        }
        types {
            #[cfg(feature = "BeatEffectSpawner+InitData")]
            pub InitData = crate::GlobalNamespace::BeatEffectSpawner_InitData;
        }
        methods {
            inst fn HandleBeatEffectDidFinish(beatEffect: __il::Gc<crate::GlobalNamespace::BeatEffect>);
            inst fn HandleNoteDidStartJump(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn Init(beatEffectPool: __il::Gc<crate::GlobalNamespace::BeatEffect_Pool>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatEffectSpawner+InitData")]
cordl_type! {
    #[il2cpp("", "BeatEffectSpawner/InitData", feature = "BeatEffectSpawner+InitData")]
    class BeatEffectSpawner_InitData: __il::Il2CppObject {
        fields {
            pub hideNoteSpawnEffect: bool,
        }
        methods {
            ctor fn New(hideNoteSpawnEffect: bool);
            inst fn _ctor(hideNoteSpawnEffect: bool) = ".ctor";
        }
    }
}
