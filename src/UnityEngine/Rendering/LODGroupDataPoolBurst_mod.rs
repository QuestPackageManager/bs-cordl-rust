use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPoolBurst", feature = "UnityEngine+Rendering+LODGroupDataPoolBurst")]
    class LODGroupDataPoolBurst: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall")]
            pub AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate")]
            pub AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall")]
            pub FreeLODGroupData_000002F2_BurstDirectCall = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate")]
            pub FreeLODGroupData_000002F2_PostfixBurstDelegate = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate;
        }
        methods {
            static fn AllocateOrGetLODGroupDataInstances(lodGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupCullingData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, lodGroupInstances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
            static fn AllocateOrGetLODGroupDataInstances_BurstManaged(lodGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupCullingData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, lodGroupInstances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32 = "AllocateOrGetLODGroupDataInstances$BurstManaged";
            static fn FreeLODGroupData(destroyedLODGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
            static fn FreeLODGroupData_BurstManaged(destroyedLODGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32 = "FreeLODGroupData$BurstManaged";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$BurstDirectCall", feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall")]
    class LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(lodGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupCullingData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, lodGroupInstances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$PostfixBurstDelegate", feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate")]
    class LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(lodGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupCullingData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, lodGroupInstances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, arg6: __il::Gc<crate::System::AsyncCallback>, arg7: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(lodGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupCullingData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, lodGroupInstances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$BurstDirectCall", feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall")]
    class LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(destroyedLODGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$PostfixBurstDelegate", feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate")]
    class LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(destroyedLODGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>, arg4: __il::Gc<crate::System::AsyncCallback>, arg5: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(destroyedLODGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, lodGroupsData: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>>, lodGroupDataHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>>, freeLODGroupDataHandles: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceIndex>>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
