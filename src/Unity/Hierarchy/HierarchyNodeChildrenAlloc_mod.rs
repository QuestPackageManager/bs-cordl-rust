use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildrenAlloc", feature = "Unity+Hierarchy+HierarchyNodeChildrenAlloc")]
    struct HierarchyNodeChildrenAlloc, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
        accessors {
            safe fn Ptr, set_Ptr: __il::Gc<__il::Il2CppObject> = 0x0;
            safe fn Size, set_Size: i32 = 0x8;
            safe fn Capacity, set_Capacity: i32 = 0xc;
            safe fn ControlBit, set_ControlBit: i32 = 0x10;
            safe fn NullCount, set_NullCount: i32 = 0x14;
            safe fn Reserved0, set_Reserved0: i32 = 0x18;
            safe fn Reserved1, set_Reserved1: i32 = 0x1c;
        }
    }
}
