use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteWaiting")]
cordl_type! {
    #[il2cpp("", "NoteWaiting", feature = "NoteWaiting")]
    class NoteWaiting: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _waitingPosition: crate::UnityEngine::Vector3,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _beatTime: f32,
        }
        methods {
            inst fn Init(beatTime: f32);
            inst fn ManualUpdate();
            ctor fn New();
            inst fn ShouldWait() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
        }
    }
}
