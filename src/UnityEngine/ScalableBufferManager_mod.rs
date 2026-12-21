use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScalableBufferManager")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScalableBufferManager", feature = "UnityEngine+ScalableBufferManager")]
    class ScalableBufferManager: __il::Il2CppObject {
        methods {
            static fn ResizeBuffers(widthScale: f32, heightScale: f32);
            static fn get_heightScaleFactor() -> f32;
            static fn get_widthScaleFactor() -> f32;
        }
    }
}
