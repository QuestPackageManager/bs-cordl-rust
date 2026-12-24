use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatLineManager")]
cordl_type! {
    #[il2cpp("", "BeatLineManager", feature = "BeatLineManager")]
    class BeatLineManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _linesYPosition: f32,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _beatLinePool: __il::Gc<crate::GlobalNamespace::BeatLine_Pool>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _activeBeatLines: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::Vector4, __il::Gc<crate::GlobalNamespace::BeatLine>>>,
            pub _removeBeatLineKeyList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub _isMidRotationValid: bool,
            pub _midRotation: f32,
            pub _rotationRange: f32,
        }
        methods {
            inst fn HandleNoteWasSpawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_isMidRotationValid() -> bool;
            inst fn get_midRotation() -> f32;
            inst fn get_rotationRange() -> f32;
        }
    }
}
