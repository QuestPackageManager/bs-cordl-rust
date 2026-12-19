#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::InstanceDataSystemBurst {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "InstanceDataSystemBurst",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "InstanceDataSystemBurst"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst")]
impl std::ops::Deref for crate::UnityEngine::Rendering::InstanceDataSystemBurst {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::InstanceDataSystemBurst {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+InstanceDataSystemBurst")]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst {
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
    )]
    pub type FreeInstances_000002A2_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
    )]
    pub type FreeInstances_000002A2_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
    )]
    pub type FreeRendererGroupInstances_000002A1_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
    )]
    pub type FreeRendererGroupInstances_000002A1_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
    )]
    pub type ReallocateInstances_000002A0_BurstDirectCall = crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
    )]
    pub type ReallocateInstances_000002A0_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate;
    pub fn FreeInstances(
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "FreeInstances"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeInstances",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instances,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FreeInstances_BurstManaged(
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "FreeInstances$BurstManaged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeInstances$BurstManaged",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instances,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FreeRendererGroupInstances(
        rendererGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "FreeRendererGroupInstances"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeRendererGroupInstances",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    rendererGroupsID,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FreeRendererGroupInstances_BurstManaged(
        rendererGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "FreeRendererGroupInstances$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeRendererGroupInstances$BurstManaged",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    rendererGroupsID,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ReallocateInstances(
        implicitInstanceIndices: bool,
        rendererGroupIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedRendererData: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
            >,
        >,
        instanceOffsets: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceCounts: quest_hook::libil2cpp::ByRef<crate::Unity::Collections::NativeArray_1<i32>>,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        instances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 11usize>(
                            "ReallocateInstances"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ReallocateInstances",
                                11usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    implicitInstanceIndices,
                    rendererGroupIDs,
                    packedRendererData,
                    instanceOffsets,
                    instanceCounts,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    instances,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ReallocateInstances_BurstManaged(
        implicitInstanceIndices: bool,
        rendererGroupIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedRendererData: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
            >,
        >,
        instanceOffsets: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceCounts: quest_hook::libil2cpp::ByRef<crate::Unity::Collections::NativeArray_1<i32>>,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        instances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 11usize>(
                            "ReallocateInstances$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ReallocateInstances$BurstManaged",
                                11usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    implicitInstanceIndices,
                    rendererGroupIDs,
                    packedRendererData,
                    instanceOffsets,
                    instanceCounts,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    instances,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::InstanceDataSystemBurst
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::InstanceDataSystemBurst
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/FreeInstances_000002A2$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/FreeInstances_000002A2$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/FreeInstances_000002A2$BurstDirectCall"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    pub fn GetFunctionPointer() -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), crate::System::IntPtr, 0usize>(
                            "GetFunctionPointer",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetFunctionPointer",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetFunctionPointerDiscard(
        arg0: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("GetFunctionPointerDiscard")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFunctionPointerDiscard", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (arg0))? };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::InstanceAllocators,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::CPUSharedInstanceData,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Invoke",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instances,
                    instanceAllocators,
                    instanceData,
                    perCameraInstanceData,
                    sharedInstanceData,
                    rendererGroupInstanceMultiHash,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/FreeInstances_000002A2$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/FreeInstances_000002A2$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/FreeInstances_000002A2$PostfixBurstDelegate"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        arg6: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg7: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 14u16, "BeginInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult> = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        instances,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        rendererGroupInstanceMultiHash,
                        arg6,
                        arg7,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EndInvoke(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 15u16, "EndInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        instances,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        rendererGroupInstanceMultiHash,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self = <Self as quest_hook::libil2cpp::Type>::class()
            .instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            (),
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (arg0, arg1))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0, arg1))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeInstances_000002A2_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeInstances_000002A2_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$BurstDirectCall"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    pub fn GetFunctionPointer() -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::System::IntPtr,
                            0usize,
                        >("GetFunctionPointer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFunctionPointer", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info.invoke_unchecked((), ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetFunctionPointerDiscard(
        arg0: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("GetFunctionPointerDiscard")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFunctionPointerDiscard", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        rendererGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1_ReadOnly<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::InstanceAllocators,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUSharedInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                        i32,
                                        crate::UnityEngine::Rendering::InstanceHandle,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            6usize,
                        >("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Invoke",
                                6usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    (),
                    (
                        rendererGroupsID,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        rendererGroupInstanceMultiHash,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/FreeRendererGroupInstances_000002A1$PostfixBurstDelegate"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        rendererGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        arg6: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg7: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 14u16, "BeginInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult> = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        rendererGroupsID,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        rendererGroupInstanceMultiHash,
                        arg6,
                        arg7,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EndInvoke(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 15u16, "EndInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        rendererGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        rendererGroupsID,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        rendererGroupInstanceMultiHash,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self = <Self as quest_hook::libil2cpp::Type>::class()
            .instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            (),
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (arg0, arg1))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0, arg1))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+FreeRendererGroupInstances_000002A1_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_FreeRendererGroupInstances_000002A1_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/ReallocateInstances_000002A0$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/ReallocateInstances_000002A0$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/ReallocateInstances_000002A0$BurstDirectCall"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    pub fn GetFunctionPointer() -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::System::IntPtr,
                            0usize,
                        >("GetFunctionPointer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFunctionPointer", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info.invoke_unchecked((), ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetFunctionPointerDiscard(
        arg0: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("GetFunctionPointerDiscard")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetFunctionPointerDiscard", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        implicitInstanceIndices: bool,
        rendererGroupIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedRendererData: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
            >,
        >,
        instanceOffsets: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceCounts: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        instances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                bool,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1<i32>,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1<i32>,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::InstanceAllocators,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Rendering::CPUSharedInstanceData,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::Rendering::InstanceHandle,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelMultiHashMap_2<
                                        i32,
                                        crate::UnityEngine::Rendering::InstanceHandle,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            11usize,
                        >("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Invoke",
                                11usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    (),
                    (
                        implicitInstanceIndices,
                        rendererGroupIDs,
                        packedRendererData,
                        instanceOffsets,
                        instanceCounts,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        instances,
                        rendererGroupInstanceMultiHash,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceDataSystemBurst/ReallocateInstances_000002A0$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceDataSystemBurst/ReallocateInstances_000002A0$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceDataSystemBurst/ReallocateInstances_000002A0$PostfixBurstDelegate"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        implicitInstanceIndices: bool,
        rendererGroupIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedRendererData: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
            >,
        >,
        instanceOffsets: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceCounts: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        instances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        arg11: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg12: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    > {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 14u16, "BeginInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult> = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        implicitInstanceIndices,
                        rendererGroupIDs,
                        packedRendererData,
                        instanceOffsets,
                        instanceCounts,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        instances,
                        rendererGroupInstanceMultiHash,
                        arg11,
                        arg12,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EndInvoke(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 15u16, "EndInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        implicitInstanceIndices: bool,
        rendererGroupIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedRendererData: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedRendererData,
            >,
        >,
        instanceOffsets: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceCounts: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        instanceAllocators: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::InstanceAllocators,
        >,
        instanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUInstanceData,
        >,
        perCameraInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUPerCameraInstanceData,
        >,
        sharedInstanceData: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::CPUSharedInstanceData,
        >,
        instances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererGroupInstanceMultiHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelMultiHashMap_2<
                i32,
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        implicitInstanceIndices,
                        rendererGroupIDs,
                        packedRendererData,
                        instanceOffsets,
                        instanceCounts,
                        instanceAllocators,
                        instanceData,
                        perCameraInstanceData,
                        sharedInstanceData,
                        instances,
                        rendererGroupInstanceMultiHash,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self = <Self as quest_hook::libil2cpp::Type>::class()
            .instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            (),
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (arg0, arg1))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        arg0: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        arg1: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0, arg1))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystemBurst+ReallocateInstances_000002A0_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceDataSystemBurst_ReallocateInstances_000002A0_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
