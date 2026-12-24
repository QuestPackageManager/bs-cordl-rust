use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutCoreEffectsSpawner")]
cordl_type! {
    #[il2cpp("", "NoteCutCoreEffectsSpawner", feature = "NoteCutCoreEffectsSpawner")]
    class NoteCutCoreEffectsSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _shockWaveYPos: f32,
            pub _noteCutParticlesEffect: __il::Gc<crate::GlobalNamespace::NoteCutParticlesEffect>,
            pub _noteDebrisSpawner: __il::Gc<crate::GlobalNamespace::NoteDebrisSpawner>,
            pub _noteCutHapticEffect: __il::Gc<crate::GlobalNamespace::NoteCutHapticEffect>,
            pub _shockwaveEffect: __il::Gc<crate::GlobalNamespace::ShockwaveEffect>,
            pub _bombExplosionEffect: __il::Gc<crate::GlobalNamespace::BombExplosionEffect>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _sliderInteractionManagers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>,
            pub _colorTypeToSliderInteractionManagerDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::ColorType, __il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>,
        }
        consts {
            kBurstSliderElementParticlesCount: i32 = 20i32;
            kBurstSliderElementSparkleParticlesCount: i32 = 50i32;
            kNormalNoteExplosionParticlesCount: i32 = 50i32;
            kNormalNoteSparkleParticlesCount: i32 = 150i32;
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn IsArcHapticsCurrentlyActive(colorType: crate::GlobalNamespace::ColorType) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn PlayHitChainNoteHapticEffect(noteCutInfo: crate::GlobalNamespace::NoteCutInfo, isChainHead: bool);
            inst fn PlayHitNoteHapticEffect(noteCutInfo: crate::GlobalNamespace::NoteCutInfo, noteData: __il::Gc<crate::GlobalNamespace::NoteData>);
            inst fn SpawnBombCutEffect(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>, noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn SpawnNoteCutEffect(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>, noteController: __il::Gc<crate::GlobalNamespace::NoteController>, sparkleParticlesCount: i32, explosionParticlesCount: i32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
