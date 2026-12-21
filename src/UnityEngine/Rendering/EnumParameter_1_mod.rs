use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+EnumParameter_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "EnumParameter`1", feature = "UnityEngine+Rendering+EnumParameter_1")]
    class EnumParameter_1<T>: crate::UnityEngine::Rendering::VolumeParameter_1<T> {
        methods {
            ctor fn New(value: T, overrideState: bool);
            inst fn _ctor(value: T, overrideState: bool) = ".ctor";
        }
    }
}
