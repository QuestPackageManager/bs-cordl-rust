#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RayTracingHelper {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.UnifiedRayTracing";
    const CLASS_NAME: &'static str = "RayTracingHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.UnifiedRayTracing",
                "RayTracingHelper",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.UnifiedRayTracing", "RayTracingHelper"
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
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
impl std::ops::Deref for crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
impl crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper {
    pub fn CreateDispatchIndirectBuffer(
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::GraphicsBuffer,
                            >,
                            0usize,
                        >("CreateDispatchIndirectBuffer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateDispatchIndirectBuffer", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer> =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateScratchBufferForBuild(
        accelStruct: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::GraphicsBuffer,
                            >,
                            1usize,
                        >("CreateScratchBufferForBuild")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateScratchBufferForBuild", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer> =
            unsafe { cordl_method_info.invoke_unchecked((), (accelStruct))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateScratchBufferForBuildAndDispatch(
        accelStruct: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        >,
        shader: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        >,
        dispatchWidth: u32,
        dispatchHeight: u32,
        dispatchDepth: u32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>>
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
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
                                >,
                                u32,
                                u32,
                                u32,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::GraphicsBuffer,
                            >,
                            5usize,
                        >("CreateScratchBufferForBuildAndDispatch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateScratchBufferForBuildAndDispatch", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    accelStruct,
                    shader,
                    dispatchWidth,
                    dispatchHeight,
                    dispatchDepth,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateScratchBufferForTrace(
        shader: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        >,
        dispatchWidth: u32,
        dispatchHeight: u32,
        dispatchDepth: u32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>>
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
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
                                >,
                                u32,
                                u32,
                                u32,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::GraphicsBuffer,
                            >,
                            4usize,
                        >("CreateScratchBufferForTrace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateScratchBufferForTrace", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer> = unsafe {
            cordl_method_info
                .invoke_unchecked((), (shader, dispatchWidth, dispatchHeight, dispatchDepth))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ResizeScratchBufferForBuild(
        accelStruct: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        >,
        scratchBuffer: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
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
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
                                >,
                                quest_hook::libil2cpp::ByRefMut<
                                    quest_hook::libil2cpp::Gc<
                                        crate::UnityEngine::GraphicsBuffer,
                                    >,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("ResizeScratchBufferForBuild")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ResizeScratchBufferForBuild", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (accelStruct, scratchBuffer))? };
        Ok(__cordl_ret.into())
    }
    pub fn ResizeScratchBufferForTrace(
        shader: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        >,
        dispatchWidth: u32,
        dispatchHeight: u32,
        dispatchDepth: u32,
        scratchBuffer: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
                            >,
                            u32,
                            u32,
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ResizeScratchBufferForTrace"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ResizeScratchBufferForTrace",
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
                    shader,
                    dispatchWidth,
                    dispatchHeight,
                    dispatchDepth,
                    scratchBuffer,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingHelper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingHelper
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
