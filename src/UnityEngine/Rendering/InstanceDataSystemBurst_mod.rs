use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst", feature = "UnityEngine+Rendering+InstanceDataSystemBurst")]
    class InstanceDataSystemBurst: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall")]
            pub FreeInstances_000002A2_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate")]
            pub FreeInstances_000002A2_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall")]
            pub FreeRendererGroupInstances_000002A1_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate")]
            pub FreeRendererGroupInstances_000002A1_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall")]
            pub ReallocateInstances_000002A0_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate")]
            pub ReallocateInstances_000002A0_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate;
        }
        methods {
            static fn FreeInstances(instances: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            static fn FreeInstances_BurstManaged(instances: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>) = "FreeInstances$BurstManaged";
            static fn FreeRendererGroupInstances(rendererGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            static fn FreeRendererGroupInstances_BurstManaged(rendererGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>) = "FreeRendererGroupInstances$BurstManaged";
            static fn ReallocateInstances(implicitInstanceIndices: bool, rendererGroupIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedRendererData: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>>, instanceOffsets: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceCounts: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, instances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            static fn ReallocateInstances_BurstManaged(implicitInstanceIndices: bool, rendererGroupIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedRendererData: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>>, instanceOffsets: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceCounts: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, instances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>) = "ReallocateInstances$BurstManaged";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/FreeInstances_000002A2$BurstDirectCall", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall")]
    class InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(instances: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/FreeInstances_000002A2$PostfixBurstDelegate", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate")]
    class InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(instances: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>, arg6: __il::Gc<crate::System::AsyncCallback>, arg7: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(instances: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::InstanceHandle>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$BurstDirectCall", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall")]
    class InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(rendererGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$PostfixBurstDelegate", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate")]
    class InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(rendererGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>, arg6: __il::Gc<crate::System::AsyncCallback>, arg7: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(rendererGroupsID: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/ReallocateInstances_000002A0$BurstDirectCall", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall")]
    class InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(implicitInstanceIndices: bool, rendererGroupIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedRendererData: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>>, instanceOffsets: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceCounts: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, instances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystemBurst/ReallocateInstances_000002A0$PostfixBurstDelegate", feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate")]
    class InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(implicitInstanceIndices: bool, rendererGroupIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedRendererData: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>>, instanceOffsets: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceCounts: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, instances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>, arg11: __il::Gc<crate::System::AsyncCallback>, arg12: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(implicitInstanceIndices: bool, rendererGroupIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, packedRendererData: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>>, instanceOffsets: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceCounts: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instanceAllocators: __il::ByRefMut<crate::UnityEngine::Rendering::InstanceAllocators>, instanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUInstanceData>, perCameraInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUPerCameraInstanceData>, sharedInstanceData: __il::ByRefMut<crate::UnityEngine::Rendering::CPUSharedInstanceData>, instances: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>>, rendererGroupInstanceMultiHash: __il::ByRefMut<crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
