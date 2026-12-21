use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpFloatParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpFloatParameter", feature = "UnityEngine+Rendering+NoInterpFloatParameter")]
    class NoInterpFloatParameter: crate::UnityEngine::Rendering::VolumeParameter_1<f32> {
        methods {
            ctor fn New(value: f32, overrideState: bool);
            inst fn _ctor(value: f32, overrideState: bool) = ".ctor";
        }
    }
}
