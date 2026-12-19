#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpUtils")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct StpUtils {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpUtils")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::Universal::StpUtils {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.Universal";
    const CLASS_NAME: &'static str = "StpUtils";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.Rendering.Universal", "StpUtils")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.Rendering.Universal", "StpUtils"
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
#[cfg(feature = "UnityEngine+Rendering+Universal+StpUtils")]
impl std::ops::Deref for crate::UnityEngine::Rendering::Universal::StpUtils {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+Universal+StpUtils")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::Universal::StpUtils {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+Universal+StpUtils")]
impl crate::UnityEngine::Rendering::Universal::StpUtils {
    pub fn CalculateJitter(
        frameIndex: i32,
        jitter: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector2>,
        allowScaling: quest_hook::libil2cpp::ByRefMut<bool>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            i32,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector2>,
                            quest_hook::libil2cpp::ByRefMut<bool>,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "CalculateJitter"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CalculateJitter",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (frameIndex, jitter, allowScaling))? };
        Ok(__cordl_ret.into())
    }
    pub fn Execute(
        renderGraph: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph,
        >,
        resourceData: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::Universal::UniversalResourceData,
        >,
        cameraData: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::Universal::UniversalCameraData,
        >,
        inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        noiseTexture: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::Universal::UniversalResourceData,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::Universal::UniversalCameraData,
                            >,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
                        ), (), quest_hook::libil2cpp::Void, 8usize>(
                            "Execute"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Execute",
                                8usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    renderGraph,
                    resourceData,
                    cameraData,
                    inputColor,
                    inputDepth,
                    inputMotion,
                    destination,
                    noiseTexture,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PopulateStpConfig(
        cameraData: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::Universal::UniversalCameraData,
        >,
        inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        debugViewIndex: i32,
        debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        noiseTexture: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
        config: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Rendering::STP_Config>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::Universal::UniversalCameraData,
                            >,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            i32,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::STP_Config,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 9usize>(
                            "PopulateStpConfig"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PopulateStpConfig",
                                9usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    cameraData,
                    inputColor,
                    inputDepth,
                    inputMotion,
                    debugViewIndex,
                    debugView,
                    destination,
                    noiseTexture,
                    config,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpUtils")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::Universal::StpUtils
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpUtils")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::Universal::StpUtils
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
