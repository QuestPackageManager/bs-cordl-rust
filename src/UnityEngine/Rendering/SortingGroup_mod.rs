use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SortingGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SortingGroup", feature = "UnityEngine+Rendering+SortingGroup")]
    class SortingGroup: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            static fn GetSortingGroupByIndex(index: i32) -> __il::Gc<crate::UnityEngine::Rendering::SortingGroup>;
            static fn GetSortingGroupByIndex_Injected(index: i32) -> crate::System::IntPtr;
            ctor fn New();
            static fn UpdateAllSortingGroups();
            inst fn _ctor() = ".ctor";
            inst fn get_index() -> i32;
            static fn get_index_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_invalidSortingGroupID() -> i32;
            inst fn get_sort3DAs2D() -> bool;
            static fn get_sort3DAs2D_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_sortAtRoot() -> bool;
            static fn get_sortAtRoot_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_sortingGroupID() -> i32;
            static fn get_sortingGroupID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingGroupOrder() -> i32;
            static fn get_sortingGroupOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingKey() -> u32;
            static fn get_sortingKey_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_sortingLayerID() -> i32;
            static fn get_sortingLayerID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingLayerName() -> __il::Gc<__il::Il2CppString>;
            static fn get_sortingLayerName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_sortingOrder() -> i32;
            static fn get_sortingOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_sortAtRoot(value: bool);
            static fn set_sortAtRoot_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_sortingLayerID(value: i32);
            static fn set_sortingLayerID_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_sortingLayerName(value: __il::Gc<__il::Il2CppString>);
            static fn set_sortingLayerName_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_sortingOrder(value: i32);
            static fn set_sortingOrder_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
