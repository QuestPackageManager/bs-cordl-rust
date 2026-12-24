use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BombCutSoundEffectManager")]
cordl_type! {
    #[il2cpp("", "BombCutSoundEffectManager", feature = "BombCutSoundEffectManager")]
    class BombCutSoundEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _volume: f32,
            pub _bombExplosionAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _bombCutSoundEffectPool: __il::Gc<crate::GlobalNamespace::BombCutSoundEffect_Pool>,
            pub _randomSoundPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
        }
        methods {
            inst fn HandleBombCutSoundEffectDidFinish(bombCutSoundEffect: __il::Gc<crate::GlobalNamespace::BombCutSoundEffect>);
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
