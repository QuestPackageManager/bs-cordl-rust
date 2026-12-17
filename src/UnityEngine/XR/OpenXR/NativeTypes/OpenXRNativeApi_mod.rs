#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct OpenXRNativeApi {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.XR.OpenXR.NativeTypes";
    const CLASS_NAME: &'static str = "OpenXRNativeApi";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.XR.OpenXR.NativeTypes",
                "OpenXRNativeApi",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.XR.OpenXR.NativeTypes", "OpenXRNativeApi"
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
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
impl std::ops::Deref for crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
impl std::ops::DerefMut for crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
impl crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi {
    pub fn xrCancelFutureEXT_ByRef1(
        cancelInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureCancelInfoEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureCancelInfoEXT,
                            >),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            1usize,
                        >("xrCancelFutureEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCancelFutureEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (cancelInfo))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCancelFutureEXT_u64_2(
        future: u64,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            1usize,
                        >("xrCancelFutureEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCancelFutureEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCancelFutureEXT_u64_ByRef0(
        instance: u64,
        cancelInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureCancelInfoEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureCancelInfoEXT,
                            >,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 2usize>(
                            "xrCancelFutureEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrCancelFutureEXT",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (instance, cancelInfo))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialAnchorEXT_ByRef_ByRefMut0(
        spatialContext: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialAnchorCreateInfoEXT,
        >,
        anchorEntityId: quest_hook::libil2cpp::ByRefMut<u64>,
        anchorEntity: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialAnchorCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrCreateSpatialAnchorEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialAnchorEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (spatialContext, createInfo, anchorEntityId, anchorEntity),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialAnchorEXT_ByRef_ByRefMut1(
        spatialContext: u64,
        pose: quest_hook::libil2cpp::ByRef<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef>,
        anchorEntityId: quest_hook::libil2cpp::ByRefMut<u64>,
        anchorEntity: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            4usize,
                        >("xrCreateSpatialAnchorEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialAnchorEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info
                .invoke_unchecked((), (spatialContext, pose, anchorEntityId, anchorEntity))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialAnchorEXT_Vector3_Quaternion_ByRefMut2(
        spatialContext: u64,
        position: crate::UnityEngine::Vector3,
        rotation: crate::UnityEngine::Quaternion,
        anchorEntityId: quest_hook::libil2cpp::ByRefMut<u64>,
        anchorEntity: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                crate::UnityEngine::Vector3,
                                crate::UnityEngine::Quaternion,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            5usize,
                        >("xrCreateSpatialAnchorEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialAnchorEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    spatialContext,
                    position,
                    rotation,
                    anchorEntityId,
                    anchorEntity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextAsyncEXT_ByRef_ByRefMut1(
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialContextCreateInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialContextCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialContextAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextAsyncEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (createInfo, future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextAsyncEXT_u64_ByRef_ByRefMut0(
        session: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialContextCreateInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialContextCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialContextAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextAsyncEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, createInfo, future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextCompleteEXT_ByRefMut1(
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialContextCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextCompleteEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextCompleteEXT_native(
        session: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialContextCompleteEXT_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextCompleteEXT_native", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextCompleteEXT_u64_ByRefMut0(
        session: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialContextCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialContextCompleteEXT_usingContext(
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialContextCompleteEXT_usingContext")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialContextCompleteEXT_usingContext", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialDiscoverySnapshotAsyncEXT(
        spatialContext: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialDiscoverySnapshotCreateInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialDiscoverySnapshotCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialDiscoverySnapshotAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialDiscoverySnapshotAsyncEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, createInfo, future))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialDiscoverySnapshotCompleteEXT_ByRef0(
        spatialContext: u64,
        createSnapshotCompletionInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionInfoEXT,
        >,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialDiscoverySnapshotCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialDiscoverySnapshotCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (spatialContext, createSnapshotCompletionInfo, completion),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialDiscoverySnapshotCompleteEXT_native(
        spatialContext: u64,
        createSnapshotCompletionInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionInfoEXT,
        >,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialDiscoverySnapshotCompleteEXT_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialDiscoverySnapshotCompleteEXT_native", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (spatialContext, createSnapshotCompletionInfo, completion),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialDiscoverySnapshotCompleteEXT_u64_1(
        spatialContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrCreateSpatialDiscoverySnapshotCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialDiscoverySnapshotCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialDiscoverySnapshotCompleteEXT_usingContext(
        spatialContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialDiscoverySnapshotCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrCreateSpatialDiscoverySnapshotCompleteEXT_usingContext")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialDiscoverySnapshotCompleteEXT_usingContext",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialEntityFromIdEXT_ByRef0(
        spatialContext: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityFromIdCreateInfoEXT,
        >,
        spatialEntity: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityFromIdCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialEntityFromIdEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialEntityFromIdEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, createInfo, spatialEntity))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialEntityFromIdEXT_u64_1(
        spatialContext: u64,
        entityId: u64,
        spatialEntity: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64, u64, quest_hook::libil2cpp::ByRefMut<u64>),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialEntityFromIdEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialEntityFromIdEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, entityId, spatialEntity))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextAsyncEXT_ByRef_ByRefMut1(
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextCreateInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialPersistenceContextAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextAsyncEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (createInfo, future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextAsyncEXT_XrSpatialPersistenceScopeEXT_ByRefMut2(
        persistenceScope: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialPersistenceContextAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextAsyncEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (persistenceScope, future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextAsyncEXT_u64_ByRef_ByRefMut0(
        session: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextCreateInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceContextCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialPersistenceContextAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextAsyncEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, createInfo, future))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextCompleteEXT_ByRefMut1(
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialPersistenceContextCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextCompleteEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextCompleteEXT_native(
        session: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialPersistenceContextCompleteEXT_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextCompleteEXT_native",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextCompleteEXT_u64_ByRefMut0(
        session: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialPersistenceContextCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (session, future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialPersistenceContextCompleteEXT_usingContext(
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrCreateSpatialPersistenceContextCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrCreateSpatialPersistenceContextCompleteEXT_usingContext")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialPersistenceContextCompleteEXT_usingContext",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future, completion))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialUpdateSnapshotEXT_ByRef_ByRefMut0(
        spatialContext: u64,
        createInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialUpdateSnapshotCreateInfoEXT,
        >,
        snapshot: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialUpdateSnapshotCreateInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrCreateSpatialUpdateSnapshotEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialUpdateSnapshotEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (spatialContext, createInfo, snapshot))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialUpdateSnapshotEXT_NativeArray_1_NativeArray_1_ByRefMut2(
        spatialContext: u64,
        entities: crate::Unity::Collections::NativeArray_1<u64>,
        componentTypes: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
        >,
        snapshot: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                crate::Unity::Collections::NativeArray_1<u64>,
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            4usize,
                        >("xrCreateSpatialUpdateSnapshotEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialUpdateSnapshotEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info
                .invoke_unchecked((), (spatialContext, entities, componentTypes, snapshot))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrCreateSpatialUpdateSnapshotEXT_u32_Il2CppObject_u32_Il2CppObject_ByRefMut1(
        spatialContext: u64,
        entityCount: u32,
        entities: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        componentTypeCount: u32,
        componentTypes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        snapshot: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            6usize,
                        >("xrCreateSpatialUpdateSnapshotEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrCreateSpatialUpdateSnapshotEXT", 6usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    spatialContext,
                    entityCount,
                    entities,
                    componentTypeCount,
                    componentTypes,
                    snapshot,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrDestroySpatialContextEXT(
        spatialContext: u64,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            1usize,
                        >("xrDestroySpatialContextEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrDestroySpatialContextEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (spatialContext))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrDestroySpatialEntityEXT(
        spatialEntity: u64,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            1usize,
                        >("xrDestroySpatialEntityEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrDestroySpatialEntityEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (spatialEntity))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrDestroySpatialPersistenceContextEXT(
        persistenceContext: u64,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            1usize,
                        >("xrDestroySpatialPersistenceContextEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrDestroySpatialPersistenceContextEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (persistenceContext))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrDestroySpatialSnapshotEXT(
        snapshot: u64,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u64),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            1usize,
                        >("xrDestroySpatialSnapshotEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrDestroySpatialSnapshotEXT", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilitiesEXT_Allocator_ByRefMut3(
        allocator: crate::Unity::Collections::Allocator,
        capabilities: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrEnumerateSpatialCapabilitiesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilitiesEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (allocator, capabilities))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilitiesEXT_u32_ByRefMut_Il2CppObject2(
        capabilityCountInput: u32,
        capabilityCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        capabilities: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrEnumerateSpatialCapabilitiesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilitiesEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (capabilityCountInput, capabilityCountOutput, capabilities),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilitiesEXT_u64_u64_Allocator_ByRefMut1(
        instance: u64,
        systemId: u64,
        allocator: crate::Unity::Collections::Allocator,
        capabilities: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrEnumerateSpatialCapabilitiesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilitiesEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (instance, systemId, allocator, capabilities))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilitiesEXT_u64_u64_u32_ByRefMut_Il2CppObject0(
        instance: u64,
        systemId: u64,
        capabilityCountInput: u32,
        capabilityCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        capabilities: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            u64,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<u32>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 5usize>(
                            "xrEnumerateSpatialCapabilitiesEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrEnumerateSpatialCapabilitiesEXT",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instance,
                    systemId,
                    capabilityCountInput,
                    capabilityCountOutput,
                    capabilities,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityComponentTypesEXT_XrSpatialCapabilityEXT_Allocator_ByRefMut3(
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        allocator: crate::Unity::Collections::Allocator,
        componentTypes: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrEnumerateSpatialCapabilityComponentTypesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityComponentTypesEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked((), (capability, allocator, componentTypes))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityComponentTypesEXT_XrSpatialCapabilityEXT_ByRefMut2(
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        capabilityComponents: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityComponentTypesEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityComponentTypesEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrEnumerateSpatialCapabilityComponentTypesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityComponentTypesEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (capability, capabilityComponents))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityComponentTypesEXT_u64_u64_XrSpatialCapabilityEXT_Allocator_ByRefMut1(
        instance: u64,
        systemId: u64,
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        allocator: crate::Unity::Collections::Allocator,
        componentTypes: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrEnumerateSpatialCapabilityComponentTypesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityComponentTypesEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (instance, systemId, capability, allocator, componentTypes),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityComponentTypesEXT_u64_u64_XrSpatialCapabilityEXT_ByRefMut0(
        instance: u64,
        systemId: u64,
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        capabilityComponents: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityComponentTypesEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityComponentTypesEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrEnumerateSpatialCapabilityComponentTypesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityComponentTypesEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info
                .invoke_unchecked((), (instance, systemId, capability, capabilityComponents))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityFeaturesEXT_XrSpatialCapabilityEXT_Allocator_ByRefMut3(
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        allocator: crate::Unity::Collections::Allocator,
        capabilityFeatures: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityFeatureEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityFeatureEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrEnumerateSpatialCapabilityFeaturesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityFeaturesEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked((), (capability, allocator, capabilityFeatures))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityFeaturesEXT_XrSpatialCapabilityEXT_u32_ByRefMut_Il2CppObject2(
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        capabilityFeatureCapacityInput: u32,
        capabilityFeatureCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        capabilityFeatures: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            4usize,
                        >("xrEnumerateSpatialCapabilityFeaturesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityFeaturesEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    capability,
                    capabilityFeatureCapacityInput,
                    capabilityFeatureCountOutput,
                    capabilityFeatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityFeaturesEXT_u64_u64_XrSpatialCapabilityEXT_Allocator_ByRefMut1(
        instance: u64,
        systemId: u64,
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        allocator: crate::Unity::Collections::Allocator,
        capabilityFeatures: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityFeatureEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityFeatureEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrEnumerateSpatialCapabilityFeaturesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialCapabilityFeaturesEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instance,
                    systemId,
                    capability,
                    allocator,
                    capabilityFeatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialCapabilityFeaturesEXT_u64_u64_XrSpatialCapabilityEXT_u32_ByRefMut_Il2CppObject0(
        instance: u64,
        systemId: u64,
        capability: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
        capabilityFeatureCapacityInput: u32,
        capabilityFeatureCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        capabilityFeatures: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            u64,
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<u32>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 6usize>(
                            "xrEnumerateSpatialCapabilityFeaturesEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrEnumerateSpatialCapabilityFeaturesEXT",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instance,
                    systemId,
                    capability,
                    capabilityFeatureCapacityInput,
                    capabilityFeatureCountOutput,
                    capabilityFeatures,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialPersistenceScopesEXT_Allocator_ByRefMut3(
        allocator: crate::Unity::Collections::Allocator,
        persistenceScopes: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrEnumerateSpatialPersistenceScopesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialPersistenceScopesEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (allocator, persistenceScopes))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialPersistenceScopesEXT_u32_ByRefMut_Il2CppObject2(
        persistenceScopeCapacityInput: u32,
        persistenceScopeCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        persistenceScopes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            3usize,
                        >("xrEnumerateSpatialPersistenceScopesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialPersistenceScopesEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    persistenceScopeCapacityInput,
                    persistenceScopeCountOutput,
                    persistenceScopes,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialPersistenceScopesEXT_u64_u64_Allocator_ByRefMut1(
        instance: u64,
        systemId: u64,
        allocator: crate::Unity::Collections::Allocator,
        persistenceScopes: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceScopeEXT,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrEnumerateSpatialPersistenceScopesEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrEnumerateSpatialPersistenceScopesEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info
                .invoke_unchecked((), (instance, systemId, allocator, persistenceScopes))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrEnumerateSpatialPersistenceScopesEXT_u64_u64_u32_ByRefMut_Il2CppObject0(
        instance: u64,
        systemId: u64,
        persistenceScopeCapacityInput: u32,
        persistenceScopeCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        persistenceScopes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            u64,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<u32>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 5usize>(
                            "xrEnumerateSpatialPersistenceScopesEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrEnumerateSpatialPersistenceScopesEXT",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    instance,
                    systemId,
                    persistenceScopeCapacityInput,
                    persistenceScopeCountOutput,
                    persistenceScopes,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferFloatEXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeArray_1<f32>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<f32>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferFloatEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferFloatEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferFloatEXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferFloatEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferFloatEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferStringEXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeArray_1<u8>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<u8>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferStringEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferStringEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferStringEXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferStringEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferStringEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint16EXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeArray_1<u16>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<u16>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferUint16EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint16EXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint16EXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferUint16EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint16EXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint32EXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeArray_1<u32>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<u32>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferUint32EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint32EXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint32EXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferUint32EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint32EXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint8EXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeArray_1<u8>>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<u8>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferUint8EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint8EXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferUint8EXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferUint8EXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferUint8EXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferVector2fEXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector2f,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector2f,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferVector2fEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferVector2fEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferVector2fEXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferVector2fEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferVector2fEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferVector3fEXT_Allocator1(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        allocator: crate::Unity::Collections::Allocator,
        buffer: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::NativeArray_1<
                crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Collections::NativeArray_1<
                                        crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            4usize,
                        >("xrGetSpatialBufferVector3fEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferVector3fEXT", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (snapshot, info, allocator, buffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrGetSpatialBufferVector3fEXT_u32_Il2CppObject0(
        snapshot: u64,
        info: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
        >,
        bufferCapacityInput: u32,
        bufferCountOutput: quest_hook::libil2cpp::ByRefMut<u32>,
        buffer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialBufferGetInfoEXT,
                                >,
                                u32,
                                quest_hook::libil2cpp::ByRefMut<u32>,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            5usize,
                        >("xrGetSpatialBufferVector3fEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrGetSpatialBufferVector3fEXT", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    snapshot,
                    info,
                    bufferCapacityInput,
                    bufferCountOutput,
                    buffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrPersistSpatialEntityAsyncEXT(
        persistenceContext: u64,
        persistInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityPersistInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityPersistInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrPersistSpatialEntityAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPersistSpatialEntityAsyncEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, persistInfo, future))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrPersistSpatialEntityCompleteEXT(
        persistenceContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrPersistSpatialEntityCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrPersistSpatialEntityCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrPersistSpatialEntityCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPersistSpatialEntityCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrPersistSpatialEntityCompleteEXT_native(
        persistenceContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrPersistSpatialEntityCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrPersistSpatialEntityCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrPersistSpatialEntityCompleteEXT_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPersistSpatialEntityCompleteEXT_native", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrPollFutureEXT_ByRef_ByRefMut1(
        pollInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
        >,
        pollResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrPollFutureEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPollFutureEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (pollInfo, pollResult))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrPollFutureEXT_native(
        instance: u64,
        pollInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
        >,
        pollResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
                            >,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 3usize>(
                            "xrPollFutureEXT_native",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrPollFutureEXT_native",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (instance, pollInfo, pollResult))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrPollFutureEXT_u64_ByRefMut2(
        future: u64,
        pollResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrPollFutureEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPollFutureEXT", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (future, pollResult))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrPollFutureEXT_u64_ByRef_ByRefMut0(
        instance: u64,
        pollInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
        >,
        pollResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
                            >,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 3usize>(
                            "xrPollFutureEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrPollFutureEXT",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult =
            unsafe { cordl_method_info.invoke_unchecked((), (instance, pollInfo, pollResult))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrPollFutureEXT_usingContext_native(
        pollInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
        >,
        pollResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus,
                            2usize,
                        >("xrPollFutureEXT_usingContext_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrPollFutureEXT_usingContext_native", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRResultStatus =
            unsafe { cordl_method_info.invoke_unchecked((), (pollInfo, pollResult))? };
        Ok(__cordl_ret.into())
    }
    pub fn xrQuerySpatialComponentDataEXT(
        snapshot: u64,
        queryCondition: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentDataQueryConditionEXT,
        >,
        queryResult: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentDataQueryResultEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentDataQueryConditionEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentDataQueryResultEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrQuerySpatialComponentDataEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrQuerySpatialComponentDataEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (snapshot, queryCondition, queryResult))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrUnpersistSpatialEntityAsyncEXT_ByRef0(
        persistenceContext: u64,
        unpersistInfo: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityUnpersistInfoEXT,
        >,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialEntityUnpersistInfoEXT,
                                >,
                                quest_hook::libil2cpp::ByRefMut<u64>,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrUnpersistSpatialEntityAsyncEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrUnpersistSpatialEntityAsyncEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, unpersistInfo, future))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrUnpersistSpatialEntityAsyncEXT_XrUuid1(
        persistenceContext: u64,
        persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid,
        future: quest_hook::libil2cpp::ByRefMut<u64>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            u64,
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid,
                            quest_hook::libil2cpp::ByRefMut<u64>,
                        ), (), crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, 3usize>(
                            "xrUnpersistSpatialEntityAsyncEXT",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "xrUnpersistSpatialEntityAsyncEXT",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, persistUuid, future))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrUnpersistSpatialEntityCompleteEXT(
        persistenceContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrUnpersistSpatialEntityCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrUnpersistSpatialEntityCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrUnpersistSpatialEntityCompleteEXT")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrUnpersistSpatialEntityCompleteEXT", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn xrUnpersistSpatialEntityCompleteEXT_native(
        persistenceContext: u64,
        future: u64,
        completion: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrUnpersistSpatialEntityCompletionEXT,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                u64,
                                u64,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrUnpersistSpatialEntityCompletionEXT,
                                >,
                            ),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult,
                            3usize,
                        >("xrUnpersistSpatialEntityCompleteEXT_native")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "xrUnpersistSpatialEntityCompleteEXT_native", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult = unsafe {
            cordl_method_info.invoke_unchecked((), (persistenceContext, future, completion))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+OpenXRNativeApi")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::XR::OpenXR::NativeTypes::OpenXRNativeApi
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
