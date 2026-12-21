use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FloatParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FloatParameter", feature = "UnityEngine+Rendering+FloatParameter")]
    class FloatParameter: crate::UnityEngine::Rendering::VolumeParameter_1<f32> {
        methods {
            inst fn Interp(from: f32, to: f32, t: f32);
            ctor fn New(value: f32, overrideState: bool);
            inst fn _ctor(value: f32, overrideState: bool) = ".ctor";
        }
    }
}
