use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModel")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModel", feature = "Unity+Hierarchy+HierarchyViewModel")]
    class HierarchyViewModel: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_FlattenedNodes: crate::Unity::Hierarchy::ReadOnlyNativeVector_1<crate::Unity::Hierarchy::HierarchyFlattenedNode>,
            pub m_Nodes: crate::Unity::Hierarchy::ReadOnlyNativeVector_1<crate::Unity::Hierarchy::HierarchyNode>,
            pub m_Version: i32,
            pub m_IsOwner: bool,
            pub FlagsChanged: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel_FlagsChangedEventHandler>,
            pub _QueryParser_k__BackingField: __il::Gc<crate::Unity::Hierarchy::IHierarchySearchQueryParser>,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewModel+BindingsMarshaller")]
            pub BindingsMarshaller = crate::Unity::Hierarchy::HierarchyViewModel_BindingsMarshaller;
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewModel+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyViewModel_Enumerator;
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewModel+FlagsChangedEventHandler")]
            pub FlagsChangedEventHandler = crate::Unity::Hierarchy::HierarchyViewModel_FlagsChangedEventHandler;
        }
        methods {
            inst fn ClearFlags(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            inst fn ClearFlagsNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            static fn ClearFlagsNode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            inst fn ClearFlagsRecursive(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            inst fn ClearFlagsRecursiveNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            static fn ClearFlagsRecursiveNode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            inst fn Contains(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn Contains_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn Create(handlePtr: crate::System::IntPtr, hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags, nodesPtr: __il::ByRefMut<crate::System::IntPtr>, nodesCount: __il::ByRefMut<i32>, indicesPtr: __il::ByRefMut<crate::System::IntPtr>, indicesCount: __il::ByRefMut<i32>, version: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn CreateHierarchyViewModel(nativePtr: crate::System::IntPtr, flattenedPtr: crate::System::IntPtr, flattenedNodesPtr: crate::System::IntPtr, flattenedNodesCount: i32, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32) -> crate::System::IntPtr;
            static fn Create_Injected(handlePtr: crate::System::IntPtr, hierarchyFlattened: crate::System::IntPtr, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags, nodesPtr: __il::ByRefMut<crate::System::IntPtr>, nodesCount: __il::ByRefMut<i32>, indicesPtr: __il::ByRefMut<crate::System::IntPtr>, indicesCount: __il::ByRefMut<i32>, version: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            static fn Destroy(nativePtr: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnumerateNodesWithAllFlags(flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable;
            virtual(1) fn Finalize();
            static fn FromIntPtr(handlePtr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>;
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyViewModel_Enumerator;
            inst fn HasAllFlags(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> bool;
            inst fn HasAllFlagsNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> bool;
            static fn HasAllFlagsNode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> bool;
            inst fn IndexOf(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn IndexOf_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn InvokeFlagsChanged(handlePtr: crate::System::IntPtr, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            ctor fn New_HierarchyFlattened_HierarchyNodeFlags0(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            ctor fn New_IntPtr_HierarchyFlattened_IntPtr_i32_IntPtr_i32_i32_1(nativePtr: crate::System::IntPtr, hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, flattenedNodesPtr: crate::System::IntPtr, flattenedNodesCount: i32, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32);
            static fn SearchBegin(handlePtr: crate::System::IntPtr);
            inst fn SetFlagsAll(flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            static fn SetFlagsAll_Injected(_unity_self: crate::System::IntPtr, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            inst fn SetFlagsNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            static fn SetFlagsNode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            inst fn SetFlagsRecursive(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            inst fn SetFlagsRecursiveNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            static fn SetFlagsRecursiveNode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, direction: crate::Unity::Hierarchy::HierarchyTraversalDirection);
            inst fn SetFlags_ByRef_HierarchyNodeFlags1(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) = "SetFlags";
            inst fn SetFlags_HierarchyNodeFlags0(flags: crate::Unity::Hierarchy::HierarchyNodeFlags) = "SetFlags";
            inst fn Update();
            static fn UpdateHierarchyViewModel(handlePtr: crate::System::IntPtr, flattenedNodesPtr: crate::System::IntPtr, flattenedNodesCount: i32, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32);
            static fn Update_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor_HierarchyFlattened_HierarchyNodeFlags0(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags) = ".ctor";
            inst fn _ctor_IntPtr_HierarchyFlattened_IntPtr_i32_IntPtr_i32_i32_1(nativePtr: crate::System::IntPtr, hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, flattenedNodesPtr: crate::System::IntPtr, flattenedNodesCount: i32, nodesPtr: crate::System::IntPtr, nodesCount: i32, version: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_FlattenedNodes() -> crate::Unity::Hierarchy::ReadOnlyNativeVector_1<crate::Unity::Hierarchy::HierarchyFlattenedNode>;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
            inst fn get_Query() -> __il::Gc<crate::Unity::Hierarchy::HierarchySearchQueryDescriptor>;
            static fn get_Query_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::HierarchySearchQueryDescriptor>;
            inst fn get_UpdateNeeded() -> bool;
            static fn get_UpdateNeeded_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_Version() -> i32;
            inst fn set_QueryParser(value: __il::Gc<crate::Unity::Hierarchy::IHierarchySearchQueryParser>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModel+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModel/BindingsMarshaller", feature = "Unity+Hierarchy+HierarchyViewModel+BindingsMarshaller")]
    class HierarchyViewModel_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToUnmanaged(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModel+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModel/Enumerator", feature = "Unity+Hierarchy+HierarchyViewModel+Enumerator")]
    struct HierarchyViewModel_Enumerator {
        fields {
            pub m_ViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_Nodes: crate::Unity::Hierarchy::ReadOnlyNativeVector_1<crate::Unity::Hierarchy::HierarchyNode>,
            pub m_Version: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor(hierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>) = ".ctor";
            inst fn get_Current() -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModel+FlagsChangedEventHandler")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModel/FlagsChangedEventHandler", feature = "Unity+Hierarchy+HierarchyViewModel+FlagsChangedEventHandler")]
    class HierarchyViewModel_FlagsChangedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(flags: crate::Unity::Hierarchy::HierarchyNodeFlags);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
