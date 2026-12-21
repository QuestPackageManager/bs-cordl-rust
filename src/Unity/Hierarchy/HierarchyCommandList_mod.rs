use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyCommandList", feature = "Unity+Hierarchy+HierarchyCommandList")]
    class HierarchyCommandList: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_IsOwner: bool,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
            pub BindingsMarshaller = crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller;
        }
        methods {
            static fn CreateCommandList(nativePtr: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Destroy(nativePtr: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            static fn FromIntPtr(handlePtr: crate::System::IntPtr) -> __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>;
            ctor fn New(nativePtr: crate::System::IntPtr);
            inst fn _ctor(nativePtr: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyCommandList/BindingsMarshaller", feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
    class HierarchyCommandList_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToUnmanaged(cmdList: __il::Gc<crate::Unity::Hierarchy::HierarchyCommandList>) -> crate::System::IntPtr;
        }
    }
}
