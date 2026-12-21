use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpIntParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpIntParameter", feature = "UnityEngine+Rendering+NoInterpIntParameter")]
    class NoInterpIntParameter: crate::UnityEngine::Rendering::VolumeParameter_1<i32> {
        methods {
            ctor fn New(value: i32, overrideState: bool);
            inst fn _ctor(value: i32, overrideState: bool) = ".ctor";
        }
    }
}
