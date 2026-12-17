#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::GPUResidentDrawerBurst {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "GPUResidentDrawerBurst",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "GPUResidentDrawerBurst"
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
#[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst")]
impl std::ops::Deref for crate::UnityEngine::Rendering::GPUResidentDrawerBurst {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::GPUResidentDrawerBurst {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawerBurst")]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst {
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
    )]
    pub type ClassifyMaterials_000000EA_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
    )]
    pub type ClassifyMaterials_000000EA_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
    )]
    pub type FindUnsupportedRenderers_000000EB_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
    )]
    pub type FindUnsupportedRenderers_000000EB_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
    )]
    pub type GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
    )]
    pub type GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate = crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate;
    pub fn ClassifyMaterials(
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        supportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        unsupportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        supportedPackedMaterialDatas: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMaterialID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ClassifyMaterials"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ClassifyMaterials",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    materialIDs,
                    batchMaterialHash,
                    supportedMaterialIDs,
                    unsupportedMaterialIDs,
                    supportedPackedMaterialDatas,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ClassifyMaterials_BurstManaged(
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        supportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        unsupportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        supportedPackedMaterialDatas: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMaterialID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ClassifyMaterials$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ClassifyMaterials$BurstManaged",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    materialIDs,
                    batchMaterialHash,
                    supportedMaterialIDs,
                    unsupportedMaterialIDs,
                    supportedPackedMaterialDatas,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FindUnsupportedRenderers(
        unsupportedMaterials: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        materialIDArrays: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::SmallEntityIdArray,
            >,
        >,
        rendererGroups: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
        >,
        unsupportedRenderers: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::Rendering::SmallEntityIdArray,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "FindUnsupportedRenderers"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FindUnsupportedRenderers",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unsupportedMaterials,
                    materialIDArrays,
                    rendererGroups,
                    unsupportedRenderers,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FindUnsupportedRenderers_BurstManaged(
        unsupportedMaterials: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        materialIDArrays: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::SmallEntityIdArray,
            >,
        >,
        rendererGroups: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
        >,
        unsupportedRenderers: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::Rendering::SmallEntityIdArray,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "FindUnsupportedRenderers$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FindUnsupportedRenderers$BurstManaged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    unsupportedMaterials,
                    materialIDArrays,
                    rendererGroups,
                    unsupportedRenderers,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetMaterialsWithChangedPackedMaterial(
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedMaterialDatas: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        packedMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        filteredMaterials: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeHashSet_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "GetMaterialsWithChangedPackedMaterial",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetMaterialsWithChangedPackedMaterial",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    materialIDs,
                    packedMaterialDatas,
                    packedMaterialHash,
                    filteredMaterials,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetMaterialsWithChangedPackedMaterial_BurstManaged(
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedMaterialDatas: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        packedMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        filteredMaterials: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeHashSet_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "GetMaterialsWithChangedPackedMaterial$BurstManaged",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetMaterialsWithChangedPackedMaterial$BurstManaged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    materialIDs,
                    packedMaterialDatas,
                    packedMaterialHash,
                    filteredMaterials,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::GPUResidentDrawerBurst
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::GPUResidentDrawerBurst
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
impl
    crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall
{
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
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        supportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        unsupportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        supportedPackedMaterialDatas: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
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
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRef<
                                crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                    crate::UnityEngine::EntityId,
                                    crate::UnityEngine::Rendering::BatchMaterialID,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::EntityId,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Invoke",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    materialIDs,
                    batchMaterialHash,
                    supportedMaterialIDs,
                    unsupportedMaterialIDs,
                    supportedPackedMaterialDatas,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/ClassifyMaterials_000000EA$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        supportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        unsupportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        supportedPackedMaterialDatas: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        arg5: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg6: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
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
                        materialIDs,
                        batchMaterialHash,
                        supportedMaterialIDs,
                        unsupportedMaterialIDs,
                        supportedPackedMaterialDatas,
                        arg5,
                        arg6,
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
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        batchMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::BatchMaterialID,
            >,
        >,
        supportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        unsupportedMaterialIDs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        supportedPackedMaterialDatas: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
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
                        materialIDs,
                        batchMaterialHash,
                        supportedMaterialIDs,
                        unsupportedMaterialIDs,
                        supportedPackedMaterialDatas,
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
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+ClassifyMaterials_000000EA_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_ClassifyMaterials_000000EA_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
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
        unsupportedMaterials: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        materialIDArrays: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::SmallEntityIdArray,
            >,
        >,
        rendererGroups: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        unsupportedRenderers: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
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
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1_ReadOnly<
                                        crate::UnityEngine::Rendering::SmallEntityIdArray,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1_ReadOnly<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            4usize,
                        >("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Invoke",
                                4usize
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
                        unsupportedMaterials,
                        materialIDArrays,
                        rendererGroups,
                        unsupportedRenderers,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/FindUnsupportedRenderers_000000EB$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        unsupportedMaterials: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        materialIDArrays: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::SmallEntityIdArray,
            >,
        >,
        rendererGroups: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        unsupportedRenderers: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
        >,
        arg4: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg5: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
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
                        unsupportedMaterials,
                        materialIDArrays,
                        rendererGroups,
                        unsupportedRenderers,
                        arg4,
                        arg5,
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
        unsupportedMaterials: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        materialIDArrays: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::Rendering::SmallEntityIdArray,
            >,
        >,
        rendererGroups: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1_ReadOnly<
                crate::UnityEngine::EntityId,
            >,
        >,
        unsupportedRenderers: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>,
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
                        unsupportedMaterials,
                        materialIDArrays,
                        rendererGroups,
                        unsupportedRenderers,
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
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+FindUnsupportedRenderers_000000EB_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_FindUnsupportedRenderers_000000EB_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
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
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedMaterialDatas: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        packedMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        filteredMaterials: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>,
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
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                                        crate::UnityEngine::EntityId,
                                        crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeHashSet_1<
                                        crate::UnityEngine::EntityId,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            4usize,
                        >("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Invoke",
                                4usize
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
                        materialIDs,
                        packedMaterialDatas,
                        packedMaterialHash,
                        filteredMaterials,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate
{
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "GPUResidentDrawerBurst/GetMaterialsWithChangedPackedMaterial_000000EC$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedMaterialDatas: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        packedMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        filteredMaterials: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>,
        >,
        arg4: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        arg5: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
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
                        materialIDs,
                        packedMaterialDatas,
                        packedMaterialHash,
                        filteredMaterials,
                        arg4,
                        arg5,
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
        materialIDs: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        packedMaterialDatas: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        packedMaterialHash: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<
                crate::UnityEngine::EntityId,
                crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
            >,
        >,
        filteredMaterials: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>,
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
                        materialIDs,
                        packedMaterialDatas,
                        packedMaterialHash,
                        filteredMaterials,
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
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawerBurst+GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::GPUResidentDrawerBurst_GetMaterialsWithChangedPackedMaterial_000000EC_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
