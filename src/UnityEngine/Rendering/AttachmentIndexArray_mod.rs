use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AttachmentIndexArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AttachmentIndexArray", feature = "UnityEngine+Rendering+AttachmentIndexArray")]
    struct AttachmentIndexArray {
        fields {
            pub a0: i32,
            pub a1: i32,
            pub a2: i32,
            pub a3: i32,
            pub a4: i32,
            pub a5: i32,
            pub a6: i32,
            pub a7: i32,
            pub activeAttachments: i32,
        }
        methods {
            inst fn _ctor(numAttachments: i32) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn get_Length() -> i32;
            inst fn set_Item(index: i32, value: i32);
        }
    }
}
