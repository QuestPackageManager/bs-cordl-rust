use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SmallIntegerArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SmallIntegerArray", feature = "UnityEngine+Rendering+SmallIntegerArray")]
    struct SmallIntegerArray {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_FixedArray: crate::Unity::Collections::FixedList32Bytes_1<i32>,
            pub m_List: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<i32>,
            pub m_IsEmbedded: bool,
            pub _Valid_k__BackingField: bool,
            pub Length: i32,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(length: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn get_Valid() -> bool;
            inst fn set_Item(index: i32, value: i32);
            inst fn set_Valid(value: bool);
        }
    }
}
