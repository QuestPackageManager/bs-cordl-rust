#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceCullingBatcherBurst {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceCullingBatcherBurst";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "InstanceCullingBatcherBurst",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "InstanceCullingBatcherBurst"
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
#[cfg(feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst")]
impl std::ops::Deref for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst")]
impl crate::UnityEngine::Rendering::InstanceCullingBatcherBurst {
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
    )]
    pub type CreateDrawBatches_0000018C_BurstDirectCall = crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
    )]
    pub type CreateDrawBatches_0000018C_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
    )]
    pub type RemoveDrawInstanceIndices_00000188_BurstDirectCall = crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
    )]
    pub type RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate;
    pub fn CreateDrawBatches(
        implicitInstanceIndices: bool,
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
        >,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMeshID,
            >,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        packedMaterialDataHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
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
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMeshID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMaterialID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawInstance,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 11usize>(
                            "CreateDrawBatches"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateDrawBatches",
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
                    instances,
                    rendererData,
                    batchMeshHash,
                    batchMaterialHash,
                    packedMaterialDataHash,
                    rangeHash,
                    drawRanges,
                    batchHash,
                    drawBatches,
                    drawInstances,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateDrawBatches_BurstManaged(
        implicitInstanceIndices: bool,
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
        >,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMeshID,
            >,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        packedMaterialDataHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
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
                                    crate::UnityEngine::Rendering::InstanceHandle,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMeshID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMaterialID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawInstance,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 11usize>(
                            "CreateDrawBatches$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateDrawBatches$BurstManaged",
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
                    instances,
                    rendererData,
                    batchMeshHash,
                    batchMaterialHash,
                    packedMaterialDataHash,
                    rangeHash,
                    drawRanges,
                    batchHash,
                    drawBatches,
                    drawInstances,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EditDrawBatch(
        key: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::DrawKey>,
        subMeshDescriptor: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::SubMeshDescriptor,
        >,
        batchHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::Rendering::DrawKey,
            i32,
        >,
        drawBatches: crate::Unity::Collections::NativeList_1<
            crate::UnityEngine::Rendering::DrawBatch,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Rendering::DrawBatch>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::Rendering::DrawKey,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::Rendering::SubMeshDescriptor,
                                >,
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            ), (), quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::DrawBatch,
                            >, 4usize>("EditDrawBatch")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "EditDrawBatch",
                                    4usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Rendering::DrawBatch> = unsafe {
            cordl_method_info
                .invoke_unchecked((), (key, subMeshDescriptor, batchHash, drawBatches))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EditDrawRange(
        key: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::RangeKey>,
        rangeHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::Rendering::RangeKey,
            i32,
        >,
        drawRanges: crate::Unity::Collections::NativeList_1<
            crate::UnityEngine::Rendering::DrawRange,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Rendering::DrawRange>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::Rendering::RangeKey,
                                >,
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            ), (), quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::DrawRange,
                            >, 3usize>("EditDrawRange")
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "EditDrawRange",
                                    3usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Rendering::DrawRange> =
            unsafe { cordl_method_info.invoke_unchecked((), (key, rangeHash, drawRanges))? };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessRenderer(
        i: i32,
        implicitInstanceIndices: bool,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::EntityId,
            crate::UnityEngine::Rendering::BatchMeshID,
        >,
        packedMaterialDataHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::EntityId,
            crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
        >,
        batchMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::EntityId,
            crate::UnityEngine::Rendering::BatchMaterialID,
        >,
        instances: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::Rendering::InstanceHandle,
        >,
        drawInstances: crate::Unity::Collections::NativeList_1<
            crate::UnityEngine::Rendering::DrawInstance,
        >,
        rangeHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::Rendering::RangeKey,
            i32,
        >,
        drawRanges: crate::Unity::Collections::NativeList_1<
            crate::UnityEngine::Rendering::DrawRange,
        >,
        batchHash: crate::Unity::Collections::NativeParallelHashMap_2<
            crate::UnityEngine::Rendering::DrawKey,
            i32,
        >,
        drawBatches: crate::Unity::Collections::NativeList_1<
            crate::UnityEngine::Rendering::DrawBatch,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            i32,
                            bool,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
                            >,
                            crate::Unity::Collections::NativeParallelHashMap_2<
                                crate::UnityEngine::EntityId,
                                crate::UnityEngine::Rendering::BatchMeshID,
                            >,
                            crate::Unity::Collections::NativeParallelHashMap_2<
                                crate::UnityEngine::EntityId,
                                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                            >,
                            crate::Unity::Collections::NativeParallelHashMap_2<
                                crate::UnityEngine::EntityId,
                                crate::UnityEngine::Rendering::BatchMaterialID,
                            >,
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::Rendering::InstanceHandle,
                            >,
                            crate::Unity::Collections::NativeList_1<
                                crate::UnityEngine::Rendering::DrawInstance,
                            >,
                            crate::Unity::Collections::NativeParallelHashMap_2<
                                crate::UnityEngine::Rendering::RangeKey,
                                i32,
                            >,
                            crate::Unity::Collections::NativeList_1<
                                crate::UnityEngine::Rendering::DrawRange,
                            >,
                            crate::Unity::Collections::NativeParallelHashMap_2<
                                crate::UnityEngine::Rendering::DrawKey,
                                i32,
                            >,
                            crate::Unity::Collections::NativeList_1<
                                crate::UnityEngine::Rendering::DrawBatch,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 12usize>(
                            "ProcessRenderer"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessRenderer",
                                12usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    i,
                    implicitInstanceIndices,
                    rendererData,
                    batchMeshHash,
                    packedMaterialDataHash,
                    batchMaterialHash,
                    instances,
                    drawInstances,
                    rangeHash,
                    drawRanges,
                    batchHash,
                    drawBatches,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn RemoveDrawBatch(
        key: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::DrawKey>,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::DrawKey>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "RemoveDrawBatch"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RemoveDrawBatch",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (key, drawRanges, rangeHash, batchHash, drawBatches))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn RemoveDrawInstanceIndices(
        drawInstanceIndices: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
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
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawInstance,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "RemoveDrawInstanceIndices"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RemoveDrawInstanceIndices",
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
                    drawInstanceIndices,
                    drawInstances,
                    rangeHash,
                    batchHash,
                    drawRanges,
                    drawBatches,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn RemoveDrawInstanceIndices_BurstManaged(
        drawInstanceIndices: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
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
                                crate::Unity::Collections::NativeArray_1<i32>,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawInstance,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::DrawKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawBatch,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "RemoveDrawInstanceIndices$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RemoveDrawInstanceIndices$BurstManaged",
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
                    drawInstanceIndices,
                    drawInstances,
                    rangeHash,
                    batchHash,
                    drawRanges,
                    drawBatches,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn RemoveDrawRange(
        key: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::RangeKey>,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawRange>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Rendering::RangeKey>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    crate::UnityEngine::Rendering::RangeKey,
                                    i32,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::DrawRange,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "RemoveDrawRange"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "RemoveDrawRange",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (key, rangeHash, drawRanges))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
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
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMeshID,
            >,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        packedMaterialDataHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
            >,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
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
                                        crate::UnityEngine::Rendering::InstanceHandle,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::EntityId,
                                        crate::UnityEngine::Rendering::BatchMeshID,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::EntityId,
                                        crate::UnityEngine::Rendering::BatchMaterialID,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::EntityId,
                                        crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::Rendering::RangeKey,
                                        i32,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawRange,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::Rendering::DrawKey,
                                        i32,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawBatch,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawInstance,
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
                        instances,
                        rendererData,
                        batchMeshHash,
                        batchMaterialHash,
                        packedMaterialDataHash,
                        rangeHash,
                        drawRanges,
                        batchHash,
                        drawBatches,
                        drawInstances,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceCullingBatcherBurst/CreateDrawBatches_0000018C$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        implicitInstanceIndices: bool,
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMeshID,
            >,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        packedMaterialDataHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
            >,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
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
                        instances,
                        rendererData,
                        batchMeshHash,
                        batchMaterialHash,
                        packedMaterialDataHash,
                        rangeHash,
                        drawRanges,
                        batchHash,
                        drawBatches,
                        drawInstances,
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
        instances: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::InstanceHandle,
            >,
        >,
        rendererData: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
        >,
        batchMeshHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMeshID,
            >,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        packedMaterialDataHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
            >,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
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
                        instances,
                        rendererData,
                        batchMeshHash,
                        batchMaterialHash,
                        packedMaterialDataHash,
                        rangeHash,
                        drawRanges,
                        batchHash,
                        drawBatches,
                        drawInstances,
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
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+CreateDrawBatches_0000018C_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_CreateDrawBatches_0000018C_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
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
        drawInstanceIndices: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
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
                                    crate::Unity::Collections::NativeArray_1<i32>,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawInstance,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::Rendering::RangeKey,
                                        i32,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        crate::UnityEngine::Rendering::DrawKey,
                                        i32,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawRange,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::DrawBatch,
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
                        drawInstanceIndices,
                        drawInstances,
                        rangeHash,
                        batchHash,
                        drawRanges,
                        drawBatches,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "InstanceCullingBatcherBurst/RemoveDrawInstanceIndices_00000188$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        drawInstanceIndices: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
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
                        drawInstanceIndices,
                        drawInstances,
                        rangeHash,
                        batchHash,
                        drawRanges,
                        drawBatches,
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
        drawInstanceIndices: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<i32>,
        >,
        drawInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawInstance,
            >,
        >,
        rangeHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::RangeKey,
                i32,
            >,
        >,
        batchHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                crate::UnityEngine::Rendering::DrawKey,
                i32,
            >,
        >,
        drawRanges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawRange,
            >,
        >,
        drawBatches: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::DrawBatch,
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
                        drawInstanceIndices,
                        drawInstances,
                        rangeHash,
                        batchHash,
                        drawRanges,
                        drawBatches,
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
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherBurst+RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::InstanceCullingBatcherBurst_RemoveDrawInstanceIndices_00000188_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
