#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODRenderingUtils")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LODRenderingUtils {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODRenderingUtils")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::LODRenderingUtils {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "LODRenderingUtils";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.Rendering", "LODRenderingUtils")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.Rendering", "LODRenderingUtils"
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
#[cfg(feature = "UnityEngine+Rendering+LODRenderingUtils")]
impl std::ops::Deref for crate::UnityEngine::Rendering::LODRenderingUtils {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+LODRenderingUtils")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::LODRenderingUtils {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+LODRenderingUtils")]
impl crate::UnityEngine::Rendering::LODRenderingUtils {
    pub fn CalculateFOVHalfAngle(fieldOfView: f32) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(f32), (), f32, 1usize>("CalculateFOVHalfAngle")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CalculateFOVHalfAngle",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (fieldOfView))? };
        Ok(__cordl_ret.into())
    }
    pub fn CalculateLODDistance(
        relativeScreenHeight: f32,
        _cordl_size: f32,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(f32, f32), (), f32, 2usize>("CalculateLODDistance")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CalculateLODDistance",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 =
            unsafe { cordl_method_info.invoke_unchecked((), (relativeScreenHeight, _cordl_size))? };
        Ok(__cordl_ret.into())
    }
    pub fn CalculateMeshLodConstant(
        lodParams: crate::UnityEngine::Rendering::LODParameters,
        screenRelativeMetric: f32,
        meshLodThreshold: f32,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::Rendering::LODParameters, f32, f32),
                            (),
                            f32,
                            3usize,
                        >("CalculateMeshLodConstant")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CalculateMeshLodConstant", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe {
            cordl_method_info
                .invoke_unchecked((), (lodParams, screenRelativeMetric, meshLodThreshold))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CalculatePerspectiveDistance(
        objPosition: crate::UnityEngine::Vector3,
        camPosition: crate::UnityEngine::Vector3,
        sqrScreenRelativeMetric: f32,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::Vector3,
                            crate::UnityEngine::Vector3,
                            f32,
                        ), (), f32, 3usize>("CalculatePerspectiveDistance")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CalculatePerspectiveDistance",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe {
            cordl_method_info
                .invoke_unchecked((), (objPosition, camPosition, sqrScreenRelativeMetric))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CalculateScreenRelativeMetricNoBias(
        lodParams: crate::UnityEngine::Rendering::LODParameters,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::Rendering::LODParameters),
                            (),
                            f32,
                            1usize,
                        >("CalculateScreenRelativeMetricNoBias")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CalculateScreenRelativeMetricNoBias", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (lodParams))? };
        Ok(__cordl_ret.into())
    }
    pub fn CalculateSqrPerspectiveDistance(
        objPosition: crate::UnityEngine::Vector3,
        camPosition: crate::UnityEngine::Vector3,
        sqrScreenRelativeMetric: f32,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::Vector3,
                            crate::UnityEngine::Vector3,
                            f32,
                        ), (), f32, 3usize>(
                            "CalculateSqrPerspectiveDistance"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CalculateSqrPerspectiveDistance",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe {
            cordl_method_info
                .invoke_unchecked((), (objPosition, camPosition, sqrScreenRelativeMetric))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetWorldReferencePoint(
        lodGroup: quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>),
                            (),
                            crate::UnityEngine::Vector3,
                            1usize,
                        >("GetWorldReferencePoint")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetWorldReferencePoint", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (lodGroup))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetWorldSpaceScale(
        lodGroup: quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>),
                            (),
                            f32,
                            1usize,
                        >("GetWorldSpaceScale")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetWorldSpaceScale", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (lodGroup))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetWorldSpaceSize(
        lodGroup: quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::LODGroup>),
                            (),
                            f32,
                            1usize,
                        >("GetWorldSpaceSize")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetWorldSpaceSize", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (lodGroup))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODRenderingUtils")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::LODRenderingUtils
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODRenderingUtils")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::LODRenderingUtils
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
