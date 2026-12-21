use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SmallEntityIdArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SmallEntityIdArray", feature = "UnityEngine+Rendering+SmallEntityIdArray")]
    struct SmallEntityIdArray {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_FixedArray: crate::Unity::Collections::FixedList32Bytes_1<crate::UnityEngine::EntityId>,
            pub m_List: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::UnityEngine::EntityId>,
            pub m_IsEmbedded: bool,
            pub _Valid_k__BackingField: bool,
            pub Length: i32,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(length: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_Item(index: i32) -> crate::UnityEngine::EntityId;
            inst fn get_Valid() -> bool;
            inst fn set_Item(index: i32, value: crate::UnityEngine::EntityId);
            inst fn set_Valid(value: bool);
        }
    }
}
