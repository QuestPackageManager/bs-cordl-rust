use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+Hierarchy")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "Hierarchy", feature = "Unity+Hierarchy+Hierarchy")]
    class Hierarchy: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_RootPtr: crate::System::IntPtr,
            pub m_VersionPtr: crate::System::IntPtr,
            pub m_IsOwner: bool,
            pub HandlerCreated: __il::Gc<crate::Unity::Hierarchy::Hierarchy_HandlerCreatedEventHandler>,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+Hierarchy+BindingsMarshaller")]
            pub BindingsMarshaller = crate::Unity::Hierarchy::Hierarchy_BindingsMarshaller;
            #[cfg(feature = "Unity+Hierarchy+Hierarchy+HandlerCreatedEventHandler")]
            pub HandlerCreatedEventHandler = crate::Unity::Hierarchy::Hierarchy_HandlerCreatedEventHandler;
        }
        methods {
            inst fn Add(parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyNode;
            inst fn AddNode(parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyNode;
            static fn AddNode_Injected(_unity_self: crate::System::IntPtr, parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, ret: __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>);
            static fn Create(handlePtr: crate::System::IntPtr, rootPtr: __il::ByRefMut<crate::System::IntPtr>, versionPtr: __il::ByRefMut<crate::System::IntPtr>) -> crate::System::IntPtr;
            static fn CreateHierarchy(nativePtr: crate::System::IntPtr, rootPtr: crate::System::IntPtr, versionPtr: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Destroy(nativePtr: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnumerateChildren(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyNodeChildren;
            inst fn EnumerateChildrenPtr(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::System::IntPtr;
            static fn EnumerateChildrenPtr_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::System::IntPtr;
            inst fn EnumerateNodeTypeHandlersBase() -> crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBaseEnumerable;
            inst fn Exists(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn Exists_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            virtual(1) fn Finalize();
            static fn FromIntPtr(handlePtr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::Hierarchy>;
            inst fn GetChildren(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchyNode>>;
            inst fn GetChildrenCount(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn GetChildrenCount_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn GetChildren_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn GetNodeTypeHandlersBaseCount() -> i32;
            static fn GetNodeTypeHandlersBaseCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetNodeTypeHandlersBaseSpan(outHandlers: crate::System::Span_1<crate::System::IntPtr>) -> i32;
            static fn GetNodeTypeHandlersBaseSpan_Injected(_unity_self: crate::System::IntPtr, outHandlers: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            inst fn GetOrCreateProperty(name: __il::Gc<__il::Il2CppString>, descriptor: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyDescriptor>) -> crate::Unity::Hierarchy::HierarchyPropertyId;
            inst fn GetOrCreatePropertyUnmanaged<T>(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::Unity::Hierarchy::HierarchyPropertyStorageType) -> crate::Unity::Hierarchy::HierarchyPropertyUnmanaged_1<T>;
            static fn GetOrCreateProperty_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, descriptor: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyDescriptor>, ret: __il::ByRefMut<crate::Unity::Hierarchy::HierarchyPropertyId>);
            inst fn GetParent(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyNode;
            static fn GetParent_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, ret: __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>);
            inst fn GetPropertyRaw(property: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, _cordl_size: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetPropertyRaw_Injected(_unity_self: crate::System::IntPtr, property: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, _cordl_size: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            static fn InvokeHandlerCreated(hierarchyPtr: crate::System::IntPtr, handlerPtr: crate::System::IntPtr);
            ctor fn New_0();
            ctor fn New_IntPtr_IntPtr_IntPtr1(nativePtr: crate::System::IntPtr, rootPtr: crate::System::IntPtr, versionPtr: crate::System::IntPtr);
            inst fn SetNodeParent(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>);
            static fn SetNodeParent_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>);
            inst fn SetParent(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>);
            inst fn SetPropertyRaw(property: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, ptr: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn SetPropertyRaw_Injected(_unity_self: crate::System::IntPtr, property: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, ptr: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            inst fn SetSortIndex(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, sortIndex: i32);
            static fn SetSortIndex_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, sortIndex: i32);
            inst fn SortChildren(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>);
            static fn SortChildren_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>);
            inst fn Update();
            static fn Update_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr_IntPtr_IntPtr1(nativePtr: crate::System::IntPtr, rootPtr: crate::System::IntPtr, versionPtr: crate::System::IntPtr) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_Root() -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
            inst fn get_UpdateNeeded() -> bool;
            static fn get_UpdateNeeded_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_Version() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+Hierarchy+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "Hierarchy/BindingsMarshaller", feature = "Unity+Hierarchy+Hierarchy+BindingsMarshaller")]
    class Hierarchy_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToUnmanaged(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+Hierarchy+HandlerCreatedEventHandler")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "Hierarchy/HandlerCreatedEventHandler", feature = "Unity+Hierarchy+Hierarchy+HandlerCreatedEventHandler")]
    class Hierarchy_HandlerCreatedEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(handler: __il::Gc<crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
