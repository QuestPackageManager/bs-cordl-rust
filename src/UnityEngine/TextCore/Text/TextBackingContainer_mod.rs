use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextBackingContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextBackingContainer", feature = "UnityEngine+TextCore+Text+TextBackingContainer")]
    struct TextBackingContainer {
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_Count: i32,
        }
        methods {
            inst fn Resize(_cordl_size: i32);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> u32;
            inst fn set_Count(value: i32);
            inst fn set_Item(index: i32, value: u32);
        }
    }
}
