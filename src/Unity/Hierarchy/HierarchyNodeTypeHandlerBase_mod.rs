use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeTypeHandlerBase")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeTypeHandlerBase", feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBase")]
    class HierarchyNodeTypeHandlerBase: __il::Il2CppObject, contract = HierarchyNodeTypeHandlerBase_Methods {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_CommandList: __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBase+BindingsMarshaller")]
            pub BindingsMarshaller = crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase_BindingsMarshaller;
            #[cfg(feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBase+ConstructorScope")]
            pub ConstructorScope = crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase_ConstructorScope;
        }
        methods {
            virtual(13) fn ChangesPending() -> bool;
            static fn ChangesPending_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn CreateNodeTypeHandlerFromType(nativePtr: crate::System::IntPtr, handlerType: __il::Gc<crate::System::Type>, hierarchyPtr: crate::System::IntPtr, cmdListPtr: crate::System::IntPtr) -> crate::System::IntPtr;
            virtual(5) fn Dispose(disposing: bool);
            static fn FromIntPtr(handlePtr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase>;
            virtual(8) fn GetDefaultNodeFlags(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> crate::Unity::Hierarchy::HierarchyNodeFlags;
            static fn GetDefaultNodeFlags_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> crate::Unity::Hierarchy::HierarchyNodeFlags;
            virtual(7) fn GetNodeHashCode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn GetNodeHashCode_Injected(_unity_self: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            virtual(6) fn GetNodeTypeName() -> __il::Gc<__il::Il2CppString>;
            static fn GetNodeTypeName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(4) fn Initialize();
            virtual(14) fn IntegrateChanges(cmdList: __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>) -> bool;
            static fn IntegrateChanges_Injected(_unity_self: crate::System::IntPtr, cmdList: crate::System::IntPtr) -> bool;
            inst fn Internal_SearchBegin(query: __il::Gc<crate::Unity::Hierarchy::HierarchySearchQueryDescriptor>);
            static fn InvokeChangesPending(handlePtr: crate::System::IntPtr) -> bool;
            static fn InvokeDispose(handlePtr: crate::System::IntPtr);
            static fn InvokeGetDefaultNodeFlags(handlePtr: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, defaultFlags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> crate::Unity::Hierarchy::HierarchyNodeFlags;
            static fn InvokeGetNodeHashCode(handlePtr: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> i32;
            static fn InvokeGetNodeTypeName(handlePtr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn InvokeInitialize(handlePtr: crate::System::IntPtr);
            static fn InvokeIntegrateChanges(handlePtr: crate::System::IntPtr, cmdListPtr: crate::System::IntPtr) -> bool;
            static fn InvokeSearchEnd(handlePtr: crate::System::IntPtr);
            static fn InvokeSearchMatch(handlePtr: crate::System::IntPtr, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn InvokeViewModelPostUpdate(handlePtr: crate::System::IntPtr, viewModelPtr: crate::System::IntPtr);
            virtual(9) fn SearchBegin(query: __il::Gc<crate::Unity::Hierarchy::HierarchySearchQueryDescriptor>);
            virtual(11) fn SearchEnd();
            virtual(10) fn SearchMatch(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn TryGetStaticNodeType(handlerType: __il::Gc<crate::System::Type>, nodeType: __il::ByRefMut<i32>) -> bool;
            virtual(12) fn ViewModelPostUpdate(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeTypeHandlerBase+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeTypeHandlerBase/BindingsMarshaller", feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBase+BindingsMarshaller")]
    class HierarchyNodeTypeHandlerBase_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToUnmanaged(handler: __il::Gc<crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeTypeHandlerBase+ConstructorScope")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeTypeHandlerBase/ConstructorScope", feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBase+ConstructorScope")]
    struct HierarchyNodeTypeHandlerBase_ConstructorScope, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(nativePtr: crate::System::IntPtr, hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, cmdList: __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>) = ".ctor";
            static fn set_CommandList(value: __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>);
            static fn set_Hierarchy(value: __il::Gc<crate::Unity::Hierarchy::Hierarchy>);
            static fn set_Ptr(value: crate::System::IntPtr);
        }
    }
}
