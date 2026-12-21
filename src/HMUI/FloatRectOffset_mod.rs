use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+FloatRectOffset")]
cordl_type! {
    #[il2cpp("HMUI", "FloatRectOffset", feature = "HMUI+FloatRectOffset")]
    class FloatRectOffset: __il::Il2CppObject {
        fields {
            pub left: f32,
            pub right: f32,
            pub top: f32,
            pub bottom: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
