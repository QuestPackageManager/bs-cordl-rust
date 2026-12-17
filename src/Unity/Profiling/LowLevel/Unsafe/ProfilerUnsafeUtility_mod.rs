#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ProfilerUnsafeUtility {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Profiling.LowLevel.Unsafe";
    const CLASS_NAME: &'static str = "ProfilerUnsafeUtility";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Unity.Profiling.LowLevel.Unsafe",
                "ProfilerUnsafeUtility",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Unity.Profiling.LowLevel.Unsafe", "ProfilerUnsafeUtility"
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
#[cfg(feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
impl std::ops::Deref for crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
impl std::ops::DerefMut for crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
impl crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility {
    pub fn BeginSample(
        markerPtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("BeginSample")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BeginSample", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (markerPtr))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateCategory__Unmanaged(
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nameLen: i32,
        colorIndex: crate::Unity::Profiling::ProfilerCategoryColor,
    ) -> quest_hook::libil2cpp::Result<u16> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            crate::Unity::Profiling::ProfilerCategoryColor,
                        ), (), u16, 3usize>("CreateCategory__Unmanaged")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateCategory__Unmanaged",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u16 =
            unsafe { cordl_method_info.invoke_unchecked((), (name, nameLen, colorIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateCounterValue__Unmanaged(
        counterPtr: quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nameLen: i32,
        categoryId: u16,
        flags: crate::Unity::Profiling::LowLevel::MarkerFlags,
        dataType: u8,
        dataUnit: u8,
        dataSize: i32,
        counterOptions: crate::Unity::Profiling::ProfilerCounterOptions,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<crate::System::IntPtr>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                i32,
                                u16,
                                crate::Unity::Profiling::LowLevel::MarkerFlags,
                                u8,
                                u8,
                                i32,
                                crate::Unity::Profiling::ProfilerCounterOptions,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            9usize,
                        >("CreateCounterValue__Unmanaged")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateCounterValue__Unmanaged", 9usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    counterPtr,
                    name,
                    nameLen,
                    categoryId,
                    flags,
                    dataType,
                    dataUnit,
                    dataSize,
                    counterOptions,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateMarker(
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        categoryId: u16,
        flags: crate::Unity::Profiling::LowLevel::MarkerFlags,
        metadataCount: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            u16,
                            crate::Unity::Profiling::LowLevel::MarkerFlags,
                            i32,
                        ), (), crate::System::IntPtr, 4usize>("CreateMarker")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateMarker",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info.invoke_unchecked((), (name, categoryId, flags, metadataCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateMarker_Injected(
        name: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        categoryId: u16,
        flags: crate::Unity::Profiling::LowLevel::MarkerFlags,
        metadataCount: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            u16,
                            crate::Unity::Profiling::LowLevel::MarkerFlags,
                            i32,
                        ), (), crate::System::IntPtr, 4usize>(
                            "CreateMarker_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateMarker_Injected",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info.invoke_unchecked((), (name, categoryId, flags, metadataCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateMarker__Unmanaged(
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nameLen: i32,
        categoryId: u16,
        flags: crate::Unity::Profiling::LowLevel::MarkerFlags,
        metadataCount: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            u16,
                            crate::Unity::Profiling::LowLevel::MarkerFlags,
                            i32,
                        ), (), crate::System::IntPtr, 5usize>(
                            "CreateMarker__Unmanaged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateMarker__Unmanaged",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info
                .invoke_unchecked((), (name, nameLen, categoryId, flags, metadataCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EndSample(
        markerPtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("EndSample")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "EndSample", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (markerPtr))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetCategoryDescription(
        categoryId: u16,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u16),
                            (),
                            crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription,
                            1usize,
                        >("GetCategoryDescription")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCategoryDescription", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription =
            unsafe { cordl_method_info.invoke_unchecked((), (categoryId))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetCategoryDescription_Injected(
        categoryId: u16,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u16,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("GetCategoryDescription_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCategoryDescription_Injected", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (categoryId, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetOrCreateMemLabel(
        areaName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        objectName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), crate::System::IntPtr, 2usize>(
                            "GetOrCreateMemLabel"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetOrCreateMemLabel",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), (areaName, objectName))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetOrCreateMemLabel_Injected(
        areaName: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>,
        objectName: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                        ), (), crate::System::IntPtr, 2usize>(
                            "GetOrCreateMemLabel_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetOrCreateMemLabel_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), (areaName, objectName))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetOrCreateMemLabel__Unmanaged(
        areaName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        areaNameLen: i32,
        objectName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        objectNameLen: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (), crate::System::IntPtr, 4usize>(
                            "GetOrCreateMemLabel__Unmanaged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetOrCreateMemLabel__Unmanaged",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info
                .invoke_unchecked((), (areaName, areaNameLen, objectName, objectNameLen))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn SetMarkerMetadata__Unmanaged(
        markerPtr: crate::System::IntPtr,
        index: i32,
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nameLen: i32,
        _cordl_type: u8,
        unit: u8,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            i32,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            u8,
                            u8,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "SetMarkerMetadata__Unmanaged"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetMarkerMetadata__Unmanaged",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (markerPtr, index, name, nameLen, _cordl_type, unit))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Utf8ToString(
        chars: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        charsLen: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                i32,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >,
                            2usize,
                        >("Utf8ToString")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Utf8ToString", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked((), (chars, charsLen))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Profiling::LowLevel::Unsafe::ProfilerUnsafeUtility
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
