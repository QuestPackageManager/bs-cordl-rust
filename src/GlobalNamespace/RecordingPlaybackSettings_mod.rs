use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingPlaybackSettings")]
cordl_type! {
    #[il2cpp("", "RecordingPlaybackSettings", feature = "RecordingPlaybackSettings")]
    class RecordingPlaybackSettings: __il::Il2CppObject {
        fields {
            pub headPositionOffset: crate::UnityEngine::Vector3,
            pub headRotationOffset: crate::UnityEngine::Vector3,
            pub headSmoothing: f32,
            pub controllersSmoothing: f32,
            pub controllersTimeOffsetSec: f32,
            pub cameraFov: f32,
        }
        methods {
            ctor fn New(headPositionOffset: crate::UnityEngine::Vector3, headRotationOffset: crate::UnityEngine::Vector3, headSmoothing: f32, controllersSmoothing: f32, controllersTimeOffsetSec: f32, cameraFov: f32);
            inst fn _ctor(headPositionOffset: crate::UnityEngine::Vector3, headRotationOffset: crate::UnityEngine::Vector3, headSmoothing: f32, controllersSmoothing: f32, controllersTimeOffsetSec: f32, cameraFov: f32) = ".ctor";
        }
    }
}
