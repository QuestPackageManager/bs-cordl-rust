use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IntParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IntParameter", feature = "UnityEngine+Rendering+IntParameter")]
    class IntParameter: crate::UnityEngine::Rendering::VolumeParameter_1<i32> {
        methods {
            inst fn Interp(from: i32, to: i32, t: f32);
            ctor fn New(value: i32, overrideState: bool);
            inst fn _ctor(value: i32, overrideState: bool) = ".ctor";
        }
    }
}
