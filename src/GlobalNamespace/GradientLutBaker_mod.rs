use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GradientLutBaker")]
cordl_type! {
    #[il2cpp("", "GradientLutBaker", feature = "GradientLutBaker")]
    class GradientLutBaker: __il::Il2CppObject {
        methods {
            static fn BakeLut(gradient: __il::Gc<crate::UnityEngine::Gradient>, width: i32, filterMode: crate::UnityEngine::FilterMode) -> __il::Gc<crate::UnityEngine::Texture2D>;
        }
    }
}
