use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst")]
    class GPUResidentDrawerBurst: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall")]
            pub ClassifyMaterials_000000EA_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate")]
            pub ClassifyMaterials_000000EA_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall")]
            pub FindUnsupportedRenderers_000000EB_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate")]
            pub FindUnsupportedRenderers_000000EB_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall")]
            pub GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate")]
            pub GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate;
        }
        methods {
            static fn ClassifyMaterials(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, batchMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>>, supportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, unsupportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>);
            static fn ClassifyMaterials_BurstManaged(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, batchMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>>, supportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, unsupportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>) = "ClassifyMaterials$BurstManaged";
            static fn FindUnsupportedRenderers(unsupportedMaterials: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, materialIDArrays: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>>, rendererGroups: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, unsupportedRenderers: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>);
            static fn FindUnsupportedRenderers_BurstManaged(unsupportedMaterials: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, materialIDArrays: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>>, rendererGroups: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, unsupportedRenderers: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>) = "FindUnsupportedRenderers$BurstManaged";
            static fn GetMaterialsWithChangedPackedMaterial(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, packedMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, filteredMaterials: __il::ByRefMut<crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>>);
            static fn GetMaterialsWithChangedPackedMaterial_BurstManaged(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, packedMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, filteredMaterials: __il::ByRefMut<crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>>) = "GetMaterialsWithChangedPackedMaterial$BurstManaged";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$BurstDirectCall", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall")]
    class GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, batchMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>>, supportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, unsupportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$PostfixBurstDelegate", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate")]
    class GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, batchMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>>, supportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, unsupportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, arg5: __il::Gc<crate::System::AsyncCallback>, arg6: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, batchMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>>, supportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, unsupportedMaterialIDs: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$BurstDirectCall", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall")]
    class GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(unsupportedMaterials: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, materialIDArrays: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>>, rendererGroups: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, unsupportedRenderers: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$PostfixBurstDelegate", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate")]
    class GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unsupportedMaterials: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, materialIDArrays: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>>, rendererGroups: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, unsupportedRenderers: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, arg4: __il::Gc<crate::System::AsyncCallback>, arg5: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(unsupportedMaterials: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, materialIDArrays: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>>, rendererGroups: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, unsupportedRenderers: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$BurstDirectCall", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall")]
    class GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, packedMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, filteredMaterials: __il::ByRefMut<crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$PostfixBurstDelegate", feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate")]
    class GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, packedMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, filteredMaterials: __il::ByRefMut<crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>>, arg4: __il::Gc<crate::System::AsyncCallback>, arg5: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(materialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, packedMaterialHash: __il::ByRef<crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, filteredMaterials: __il::ByRefMut<crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
