use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerCategoryDescription")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerCategoryDescription", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerCategoryDescription")]
    struct ProfilerCategoryDescription, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn Id, set_Id: u16 = 0x0;
            safe fn Flags, set_Flags: u16 = 0x2;
            safe fn Color, set_Color: crate::UnityEngine::Color32 = 0x4;
            safe fn reserved0, set_reserved0: i32 = 0x8;
            safe fn NameUtf8Len, set_NameUtf8Len: i32 = 0xc;
            safe fn NameUtf8, set_NameUtf8: __il::Gc<__il::Il2CppObject> = 0x10;
        }
    }
}
