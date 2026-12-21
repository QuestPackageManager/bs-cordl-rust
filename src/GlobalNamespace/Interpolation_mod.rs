use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Interpolation")]
cordl_type! {
    #[il2cpp("", "Interpolation", feature = "Interpolation")]
    class Interpolation: __il::Il2CppObject {
        methods {
            static fn Interpolate(t: f32, easeType: crate::GlobalNamespace::EaseType) -> f32;
        }
    }
}
