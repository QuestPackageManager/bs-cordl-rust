use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextAreaAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextAreaAttribute", feature = "UnityEngine+TextAreaAttribute")]
    class TextAreaAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub minLines: i32,
            pub maxLines: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_i32_1(minLines: i32, maxLines: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_1(minLines: i32, maxLines: i32) = ".ctor";
        }
    }
}
