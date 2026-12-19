#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODGroupDataPoolBurst {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::LODGroupDataPoolBurst {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODGroupDataPoolBurst";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "LODGroupDataPoolBurst",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "LODGroupDataPoolBurst"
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
#[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst")]
impl std::ops::Deref for crate::UnityEngine::Rendering::LODGroupDataPoolBurst {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::LODGroupDataPoolBurst {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+LODGroupDataPoolBurst")]
impl crate::UnityEngine::Rendering::LODGroupDataPoolBurst {
    #[cfg(
        feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
    )]
    pub type AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
    )]
    pub type AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate;
    #[cfg(
        feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
    )]
    pub type FreeLODGroupData_000002F2_BurstDirectCall = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall;
    #[cfg(
        feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
    )]
    pub type FreeLODGroupData_000002F2_PostfixBurstDelegate = crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate;
    pub fn AllocateOrGetLODGroupDataInstances(
        lodGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
        >,
        lodGroupCullingData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupCullingData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        lodGroupInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupCullingData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                        ), (), i32, 6usize>(
                            "AllocateOrGetLODGroupDataInstances"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AllocateOrGetLODGroupDataInstances",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    lodGroupsID,
                    lodGroupsData,
                    lodGroupCullingData,
                    lodGroupDataHash,
                    freeLODGroupDataHandles,
                    lodGroupInstances,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AllocateOrGetLODGroupDataInstances_BurstManaged(
        lodGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
        >,
        lodGroupCullingData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupCullingData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        lodGroupInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupCullingData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                        ), (), i32, 6usize>(
                            "AllocateOrGetLODGroupDataInstances$BurstManaged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AllocateOrGetLODGroupDataInstances$BurstManaged",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    lodGroupsID,
                    lodGroupsData,
                    lodGroupCullingData,
                    lodGroupDataHash,
                    freeLODGroupDataHandles,
                    lodGroupInstances,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FreeLODGroupData(
        destroyedLODGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                        ), (), i32, 4usize>("FreeLODGroupData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeLODGroupData",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    destroyedLODGroupsID,
                    lodGroupsData,
                    lodGroupDataHash,
                    freeLODGroupDataHandles,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn FreeLODGroupData_BurstManaged(
        destroyedLODGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                        ), (), i32, 4usize>("FreeLODGroupData$BurstManaged")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FreeLODGroupData$BurstManaged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    destroyedLODGroupsID,
                    lodGroupsData,
                    lodGroupDataHash,
                    freeLODGroupDataHandles,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::LODGroupDataPoolBurst
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::LODGroupDataPoolBurst
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
impl crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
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
        lodGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupData,
            >,
        >,
        lodGroupCullingData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupCullingData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        lodGroupInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::LODGroupData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::LODGroupCullingData,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeParallelHashMap_2<
                                        i32,
                                        crate::UnityEngine::Rendering::GPUInstanceIndex,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeList_1<
                                        crate::UnityEngine::Rendering::GPUInstanceIndex,
                                    >,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::Rendering::GPUInstanceIndex,
                                    >,
                                >,
                            ),
                            (),
                            i32,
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
        let __cordl_ret: i32 = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    (),
                    (
                        lodGroupsID,
                        lodGroupsData,
                        lodGroupCullingData,
                        lodGroupDataHash,
                        freeLODGroupDataHandles,
                        lodGroupInstances,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "LODGroupDataPoolBurst/AllocateOrGetLODGroupDataInstances_000002F3$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        lodGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupData,
            >,
        >,
        lodGroupCullingData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupCullingData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        lodGroupInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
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
                        lodGroupsID,
                        lodGroupsData,
                        lodGroupCullingData,
                        lodGroupDataHash,
                        freeLODGroupDataHandles,
                        lodGroupInstances,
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
    ) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 15u16, "EndInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        lodGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupData,
            >,
        >,
        lodGroupCullingData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupCullingData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        lodGroupInstances: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        lodGroupsID,
                        lodGroupsData,
                        lodGroupCullingData,
                        lodGroupDataHash,
                        freeLODGroupDataHandles,
                        lodGroupInstances,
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
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_AllocateOrGetLODGroupDataInstances_000002F3_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$BurstDirectCall";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$BurstDirectCall",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$BurstDirectCall"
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
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
impl
    crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall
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
        destroyedLODGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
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
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::LODGroupData,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeParallelHashMap_2<
                                    i32,
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::NativeList_1<
                                    crate::UnityEngine::Rendering::GPUInstanceIndex,
                                >,
                            >,
                        ), (), i32, 4usize>("Invoke")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Invoke",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    destroyedLODGroupsID,
                    lodGroupsData,
                    lodGroupDataHash,
                    freeLODGroupDataHandles,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_BurstDirectCall"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_BurstDirectCall {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    __cordl_parent: crate::System::MulticastDelegate,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$PostfixBurstDelegate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Rendering",
                        "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$PostfixBurstDelegate",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Rendering",
                            "LODGroupDataPoolBurst/FreeLODGroupData_000002F2$PostfixBurstDelegate"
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
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
impl std::ops::Deref
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
impl std::ops::DerefMut
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
impl crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    pub fn BeginInvoke(
        &mut self,
        destroyedLODGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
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
                        destroyedLODGroupsID,
                        lodGroupsData,
                        lodGroupDataHash,
                        freeLODGroupDataHandles,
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
    ) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 15u16, "EndInvoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(self, (arg0))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        destroyedLODGroupsID: quest_hook::libil2cpp::ByRef<
            crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
        >,
        lodGroupsData: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::LODGroupData,
            >,
        >,
        lodGroupDataHash: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeParallelHashMap_2<
                i32,
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
        freeLODGroupDataHandles: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeList_1<
                crate::UnityEngine::Rendering::GPUInstanceIndex,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (
                        destroyedLODGroupsID,
                        lodGroupsData,
                        lodGroupDataHash,
                        freeLODGroupDataHandles,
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
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupDataPoolBurst+FreeLODGroupData_000002F2_PostfixBurstDelegate"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Rendering::LODGroupDataPoolBurst_FreeLODGroupData_000002F2_PostfixBurstDelegate {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
