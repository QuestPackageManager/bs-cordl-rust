use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenProcessor", feature = "UnityEngine+Rendering+GPUDrivenProcessor")]
    class GPUDrivenProcessor: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub _scratchMeshes_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>,
            pub _scratchMaterials_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUDrivenProcessor+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Rendering::GPUDrivenProcessor_BindingsMarshaller;
        }
        methods {
            static fn ClassifyMaterials(materialIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, unsupportedMaterialIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, supportedMaterialIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, supportedPackedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>) -> i32;
            static fn ClassifyMaterialsImpl(materialIDs: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, unsupportedMaterialIDs: crate::System::Span_1<crate::UnityEngine::EntityId>, supportedMaterialIDs: crate::System::Span_1<crate::UnityEngine::EntityId>, supportedPackedMaterialDatas: crate::System::Span_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>) -> i32;
            static fn ClassifyMaterialsImpl_Injected(materialIDs: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, unsupportedMaterialIDs: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, supportedMaterialIDs: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, supportedPackedMaterialDatas: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            inst fn ClearMaterialFilters();
            static fn ClearMaterialFilters_Injected(_unity_self: crate::System::IntPtr);
            inst fn Destroy();
            inst fn DisableGPUDrivenRendering(renderersID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>);
            static fn DisableGPUDrivenRendering_Injected(_unity_self: crate::System::IntPtr, renderersID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn DispatchLODGroupData_GPUDrivenLODGroupDataCallback1(lodGroupID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>) = "DispatchLODGroupData";
            inst fn DispatchLODGroupData_GPUDrivenLODGroupDataNativeCallback_GPUDrivenLODGroupDataCallback0(lodGroupID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataNativeCallback>, param: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>) = "DispatchLODGroupData";
            static fn DispatchLODGroupData_Injected(_unity_self: crate::System::IntPtr, lodGroupID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataNativeCallback>, param: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>);
            inst fn Dispose();
            inst fn EnableGPUDrivenRenderingAndDispatchRendererData_GPUDrivenRendererDataCallback__cordl_bool1(renderersID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>, materialUpdateOnly: bool) = "EnableGPUDrivenRenderingAndDispatchRendererData";
            inst fn EnableGPUDrivenRenderingAndDispatchRendererData_GPUDrivenRendererDataNativeCallback_List_1_List_1_GPUDrivenRendererDataCallback__cordl_bool0(renderersID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataNativeCallback>, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>, param: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>, materialUpdateOnly: bool) = "EnableGPUDrivenRenderingAndDispatchRendererData";
            static fn EnableGPUDrivenRenderingAndDispatchRendererData_Injected(_unity_self: crate::System::IntPtr, renderersID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataNativeCallback>, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>, param: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>, materialUpdateOnly: bool);
            virtual(1) fn Finalize();
            static fn Internal_Create() -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_scratchMaterials() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn get_scratchMeshes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>;
            inst fn set_enablePartialRendering(value: bool);
            static fn set_enablePartialRendering_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_scratchMaterials(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn set_scratchMeshes(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenProcessor+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenProcessor/BindingsMarshaller", feature = "UnityEngine+Rendering+GPUDrivenProcessor+BindingsMarshaller")]
    class GPUDrivenProcessor_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(obj: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>) -> crate::System::IntPtr;
        }
    }
}
