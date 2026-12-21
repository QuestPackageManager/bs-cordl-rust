use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroup", feature = "UnityEngine+Rendering+BatchRendererGroup")]
    class BatchRendererGroup: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_GroupHandle: crate::System::IntPtr,
            pub m_PerformCulling: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnPerformCulling>,
            pub m_FinishedCulling: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnFinishedCulling>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+BatchRendererGroup+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Rendering::BatchRendererGroup_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+Rendering+BatchRendererGroup+OnFinishedCulling")]
            pub OnFinishedCulling = crate::UnityEngine::Rendering::BatchRendererGroup_OnFinishedCulling;
            #[cfg(feature = "UnityEngine+Rendering+BatchRendererGroup+OnPerformCulling")]
            pub OnPerformCulling = crate::UnityEngine::Rendering::BatchRendererGroup_OnPerformCulling;
        }
        methods {
            inst fn AddBatch(batchMetadata: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::MetadataValue>, buffer: crate::UnityEngine::GraphicsBufferHandle) -> crate::UnityEngine::Rendering::BatchID;
            inst fn AddDrawCommandBatch(values: crate::System::IntPtr, count: i32, buffer: crate::UnityEngine::GraphicsBufferHandle, bufferOffset: u32, windowSize: u32) -> crate::UnityEngine::Rendering::BatchID;
            static fn AddDrawCommandBatch_Injected(_unity_self: crate::System::IntPtr, values: crate::System::IntPtr, count: i32, buffer: __il::ByRef<crate::UnityEngine::GraphicsBufferHandle>, bufferOffset: u32, windowSize: u32, ret: __il::ByRefMut<crate::UnityEngine::Rendering::BatchID>);
            static fn Create(group: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>, userContext: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            static fn Destroy(groupHandle: crate::System::IntPtr);
            inst fn Dispose();
            static fn GetBufferTarget() -> crate::UnityEngine::Rendering::BatchBufferTarget;
            static fn InvokeOnFinishedCulling(group: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>, customCullingResult: crate::System::IntPtr);
            static fn InvokeOnPerformCulling(group: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>, context: __il::ByRefMut<crate::UnityEngine::Rendering::BatchRendererCullingOutput>, lodParameters: __il::ByRefMut<crate::UnityEngine::Rendering::LODParameters>, userContext: crate::System::IntPtr);
            ctor fn New(info: crate::UnityEngine::Rendering::BatchRendererGroupCreateInfo);
            static fn OcclusionTestAABB(occlusionBuffer: crate::System::IntPtr, aabb: crate::UnityEngine::Bounds) -> bool;
            static fn OcclusionTestAABB_Injected(occlusionBuffer: crate::System::IntPtr, aabb: __il::ByRef<crate::UnityEngine::Bounds>) -> bool;
            inst fn RegisterMaterials(materialID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, batchMaterialID: crate::System::Span_1<crate::UnityEngine::Rendering::BatchMaterialID>);
            static fn RegisterMaterials_Injected(_unity_self: crate::System::IntPtr, materialID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, batchMaterialID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn RegisterMeshes(meshID: crate::System::ReadOnlySpan_1<crate::UnityEngine::EntityId>, batchMeshID: crate::System::Span_1<crate::UnityEngine::Rendering::BatchMeshID>);
            static fn RegisterMeshes_Injected(_unity_self: crate::System::IntPtr, meshID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, batchMeshID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn RemoveBatch(batchID: crate::UnityEngine::Rendering::BatchID);
            inst fn RemoveDrawCommandBatch(batchID: crate::UnityEngine::Rendering::BatchID);
            static fn RemoveDrawCommandBatch_Injected(_unity_self: crate::System::IntPtr, batchID: __il::ByRef<crate::UnityEngine::Rendering::BatchID>);
            inst fn UnregisterMaterial(material: crate::UnityEngine::Rendering::BatchMaterialID);
            static fn UnregisterMaterial_Injected(_unity_self: crate::System::IntPtr, material: __il::ByRef<crate::UnityEngine::Rendering::BatchMaterialID>);
            inst fn UnregisterMesh(mesh: crate::UnityEngine::Rendering::BatchMeshID);
            static fn UnregisterMesh_Injected(_unity_self: crate::System::IntPtr, mesh: __il::ByRef<crate::UnityEngine::Rendering::BatchMeshID>);
            inst fn _ctor(info: crate::UnityEngine::Rendering::BatchRendererGroupCreateInfo) = ".ctor";
            static fn get_BufferTarget() -> crate::UnityEngine::Rendering::BatchBufferTarget;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroup+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroup/BindingsMarshaller", feature = "UnityEngine+Rendering+BatchRendererGroup+BindingsMarshaller")]
    class BatchRendererGroup_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(batchRendererGroup: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroup+OnFinishedCulling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroup/OnFinishedCulling", feature = "UnityEngine+Rendering+BatchRendererGroup+OnFinishedCulling")]
    class BatchRendererGroup_OnFinishedCulling: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(customCullingResult: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroup+OnPerformCulling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroup/OnPerformCulling", feature = "UnityEngine+Rendering+BatchRendererGroup+OnPerformCulling")]
    class BatchRendererGroup_OnPerformCulling: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(rendererGroup: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>, cullingContext: crate::UnityEngine::Rendering::BatchCullingContext, cullingOutput: crate::UnityEngine::Rendering::BatchCullingOutput, userContext: crate::System::IntPtr) -> crate::Unity::Jobs::JobHandle;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
