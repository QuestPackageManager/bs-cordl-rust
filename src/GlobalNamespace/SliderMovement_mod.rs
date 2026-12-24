use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderMovement")]
cordl_type! {
    #[il2cpp("", "SliderMovement", feature = "SliderMovement")]
    class SliderMovement: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub movementDidFinishEvent: __il::Gc<crate::System::Action>,
            pub movementDidMoveEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub headDidMovePastCutMarkEvent: __il::Gc<crate::System::Action>,
            pub tailDidMovePastCutMarkEvent: __il::Gc<crate::System::Action>,
            pub _localPosition: crate::UnityEngine::Vector3,
            pub _worldRotation: crate::UnityEngine::Quaternion,
            pub _sliderData: __il::Gc<crate::GlobalNamespace::SliderData>,
            pub _sliderSpawnData: crate::GlobalNamespace::SliderSpawnData,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _movementEndReported: bool,
            pub _headDidMovePastCutMarkReported: bool,
            pub _tailDidMovePastCutMarkReported: bool,
            pub _timeSinceHeadNoteJump: f32,
        }
        methods {
            inst fn Init(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn ManualUpdate();
            ctor fn New();
            inst fn StartMovement();
            inst fn _ctor() = ".ctor";
            inst fn add_headDidMovePastCutMarkEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_movementDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_movementDidMoveEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn add_tailDidMovePastCutMarkEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_timeSinceHeadNoteJump() -> f32;
            inst fn remove_headDidMovePastCutMarkEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_movementDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_movementDidMoveEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_tailDidMovePastCutMarkEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
