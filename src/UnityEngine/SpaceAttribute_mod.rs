use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpaceAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpaceAttribute", feature = "UnityEngine+SpaceAttribute")]
    class SpaceAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub height: f32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_f32_1(height: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_f32_1(height: f32) = ".ctor";
        }
    }
}
