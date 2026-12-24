use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FPSCounter")]
cordl_type! {
    #[il2cpp("", "FPSCounter", feature = "FPSCounter")]
    class FPSCounter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _currentFPS_k__BackingField: i32,
            pub _lowestFPS_k__BackingField: i32,
            pub _highestFPS_k__BackingField: i32,
            pub _droppedFrames_k__BackingField: i32,
            pub _timeBuffer: f32,
            pub _frameCounter: i32,
            pub _minDeltaTime: f32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_currentFPS() -> i32;
            inst fn get_droppedFrames() -> i32;
            inst fn get_highestFPS() -> i32;
            inst fn get_lowestFPS() -> i32;
            inst fn set_currentFPS(value: i32);
            inst fn set_droppedFrames(value: i32);
            inst fn set_highestFPS(value: i32);
            inst fn set_lowestFPS(value: i32);
        }
    }
}
