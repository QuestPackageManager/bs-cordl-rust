use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattened")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattened", feature = "Unity+Hierarchy+HierarchyFlattened")]
    class HierarchyFlattened: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_NodesPtr: crate::System::IntPtr,
            pub m_NodesCount: i32,
            pub m_Version: i32,
            pub m_IsOwner: bool,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyFlattened+BindingsMarshaller")]
            pub BindingsMarshaller = crate::Unity::Hierarchy::HierarchyFlattened_BindingsMarshaller;
            #[cfg(feature = "Unity+Hierarchy+HierarchyFlattened+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyFlattened_Enumerator;
        }
        methods {
            inst fn Contains(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn Contains_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn Create(handlePtr: crate::System::IntPtr, hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, nodesPtr: __il::ByRefMut<crate::System::IntPtr>, nodesCount: __il::ByRefMut<i32>, version: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn CreateHierarchyFlattened(nativePtr: crate::System::IntPtr, hierarchyPtr: crate::System::IntPtr, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32) -> crate::System::IntPtr;
            static fn Create_Injected(handlePtr: crate::System::IntPtr, hierarchy: crate::System::IntPtr, nodesPtr: __il::ByRefMut<crate::System::IntPtr>, nodesCount: __il::ByRefMut<i32>, version: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn Destroy(nativePtr: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnumerateChildren(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyFlattenedNodeChildren;
            virtual(1) fn Finalize();
            static fn FromIntPtr(handlePtr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>;
            inst fn GetChildrenCount(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn GetChildrenCount_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyFlattened_Enumerator;
            inst fn IndexOf(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn IndexOf_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            ctor fn New_Hierarchy0(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>);
            ctor fn New_IntPtr_Hierarchy_IntPtr_i32_i32_1(nativePtr: crate::System::IntPtr, hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32);
            inst fn Update();
            static fn UpdateHierarchyFlattened(handlePtr: crate::System::IntPtr, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32);
            static fn Update_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor_Hierarchy0(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>) = ".ctor";
            inst fn _ctor_IntPtr_Hierarchy_IntPtr_i32_i32_1(nativePtr: crate::System::IntPtr, hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Hierarchy() -> __il::Gc<crate::Unity::Hierarchy::Hierarchy>;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> __il::ByRefMut<crate::Unity::Hierarchy::HierarchyFlattenedNode>;
            inst fn get_NodesPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_UpdateNeeded() -> bool;
            static fn get_UpdateNeeded_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_Version() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattened+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattened/BindingsMarshaller", feature = "Unity+Hierarchy+HierarchyFlattened+BindingsMarshaller")]
    class HierarchyFlattened_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattened+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattened/Enumerator", feature = "Unity+Hierarchy+HierarchyFlattened+Enumerator")]
    struct HierarchyFlattened_Enumerator {
        fields {
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_NodesPtr: __il::Gc<__il::Il2CppObject>,
            pub m_NodesCount: i32,
            pub m_Version: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>) = ".ctor";
            inst fn get_Current() -> __il::ByRefMut<crate::Unity::Hierarchy::HierarchyFlattenedNode>;
        }
    }
}
