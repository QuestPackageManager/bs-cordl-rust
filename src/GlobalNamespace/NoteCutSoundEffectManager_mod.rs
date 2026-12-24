use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutSoundEffectManager")]
cordl_type! {
    #[il2cpp("", "NoteCutSoundEffectManager", feature = "NoteCutSoundEffectManager")]
    class NoteCutSoundEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteCutSoundEffectDidFinishEvent,
        }
        fields {
            pub _audioSamplesBeatAlignOffset: f32,
            pub _longCutEffectsAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _shortCutEffectsAudioClips: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _testAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _initData: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffectManager_InitData>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _noteCutSoundEffectPool: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect_Pool>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _handleWrongSaberTypeAsGood_k__BackingField: bool,
            pub _randomLongCutSoundPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _randomShortCutSoundPicker: __il::Gc<crate::GlobalNamespace::RandomObjectPicker_1<__il::Gc<crate::UnityEngine::AudioClip>>>,
            pub _prevNoteATime: f32,
            pub _prevNoteBTime: f32,
            pub _prevNoteASoundEffect: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>,
            pub _prevNoteBSoundEffect: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>,
            pub _beatAlignOffset: f32,
            pub _scheduleAheadTimeSec: f32,
            pub _useTestAudioClips: bool,
            pub _noteCutSoundEffectPoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>>>,
            pub _noteControllersWaitingForSoundEffect: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::NoteController>>>,
        }
        consts {
            kDenseNotesVolumeMul: f32 = 0.9f32;
            kMaxNumberOfEffects: i32 = 64i32;
            kScheduleLeadTimeSec: f32 = 0.3f32;
            kTwoNotesAtTheSameTimeVolumeMul: f32 = 0.9f32;
        }
        types {
            #[cfg(feature = "NoteCutSoundEffectManager+InitData")]
            pub InitData = crate::GlobalNamespace::NoteCutSoundEffectManager_InitData;
        }
        methods {
            inst fn HandleNoteCutSoundEffectDidFinish(noteCutSoundEffect: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>);
            inst fn HandleNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasDespawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteWasSpawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn IndexOfWaitingNoteController(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) -> i32;
            inst fn IsNoteCutSoundEffectDue(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> bool;
            inst fn IsSupportedNote(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveWaitingNoteController(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn SpawnDueWaitingNoteCutSoundEffects();
            inst fn SpawnFirstWaitingNoteCutSoundEffects(count: i32);
            inst fn SpawnNoteCutSoundEffect(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_handleWrongSaberTypeAsGood() -> bool;
            inst fn set_handleWrongSaberTypeAsGood(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutSoundEffectManager+InitData")]
cordl_type! {
    #[il2cpp("", "NoteCutSoundEffectManager/InitData", feature = "NoteCutSoundEffectManager+InitData")]
    class NoteCutSoundEffectManager_InitData: __il::Il2CppObject {
        fields {
            pub useTestAudioClips: bool,
            pub ignoreBadCuts: bool,
        }
        methods {
            ctor fn New(useTestAudioClips: bool, ignoreBadCuts: bool);
            inst fn _ctor(useTestAudioClips: bool, ignoreBadCuts: bool) = ".ctor";
        }
    }
}
