#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXManager")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct VFXManager {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXManager")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::VFX::VFXManager {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.VFX";
    const CLASS_NAME: &'static str = "VFXManager";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.VFX", "VFXManager")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "UnityEngine.VFX", "VFXManager"))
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
#[cfg(feature = "UnityEngine+VFX+VFXManager")]
impl std::ops::Deref for crate::UnityEngine::VFX::VFXManager {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+VFXManager")]
impl std::ops::DerefMut for crate::UnityEngine::VFX::VFXManager {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+VFXManager")]
impl crate::UnityEngine::VFX::VFXManager {
    pub fn Internal_ProcessCameraCommand(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings,
        cullResults: crate::System::IntPtr,
        customPassCullResults: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            crate::UnityEngine::VFX::VFXCameraXRSettings,
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_ProcessCameraCommand"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_ProcessCameraCommand",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (cam, cmd, camXRSettings, cullResults, customPassCullResults),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Internal_ProcessCameraCommand_Injected(
        cam: crate::System::IntPtr,
        cmd: crate::System::IntPtr,
        camXRSettings: quest_hook::libil2cpp::ByRef<crate::UnityEngine::VFX::VFXCameraXRSettings>,
        cullResults: crate::System::IntPtr,
        customPassCullResults: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::VFX::VFXCameraXRSettings,
                            >,
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Internal_ProcessCameraCommand_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Internal_ProcessCameraCommand_Injected",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (cam, cmd, camXRSettings, cullResults, customPassCullResults),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IsCameraBufferNeeded(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::VFX::VFXCameraBufferTypes> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>),
                            (),
                            crate::UnityEngine::VFX::VFXCameraBufferTypes,
                            1usize,
                        >("IsCameraBufferNeeded")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsCameraBufferNeeded", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::VFX::VFXCameraBufferTypes =
            unsafe { cordl_method_info.invoke_unchecked((), (cam))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsCameraBufferNeeded_Injected(
        cam: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::VFX::VFXCameraBufferTypes> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            crate::UnityEngine::VFX::VFXCameraBufferTypes,
                            1usize,
                        >("IsCameraBufferNeeded_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsCameraBufferNeeded_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::VFX::VFXCameraBufferTypes =
            unsafe { cordl_method_info.invoke_unchecked((), (cam))? };
        Ok(__cordl_ret.into())
    }
    pub fn PrepareCamera_Camera0(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("PrepareCamera")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PrepareCamera", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (cam))? };
        Ok(__cordl_ret.into())
    }
    pub fn PrepareCamera_Injected(
        cam: crate::System::IntPtr,
        camXRSettings: quest_hook::libil2cpp::ByRef<crate::UnityEngine::VFX::VFXCameraXRSettings>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::VFX::VFXCameraXRSettings,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PrepareCamera_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PrepareCamera_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (cam, camXRSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn PrepareCamera_VFXCameraXRSettings1(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::VFX::VFXCameraXRSettings,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PrepareCamera"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PrepareCamera",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (cam, camXRSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn ProcessCameraCommand(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        camXRSettings: crate::UnityEngine::VFX::VFXCameraXRSettings,
        results: crate::UnityEngine::Rendering::CullingResults,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            crate::UnityEngine::VFX::VFXCameraXRSettings,
                            crate::UnityEngine::Rendering::CullingResults,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "ProcessCameraCommand"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ProcessCameraCommand",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (cam, cmd, camXRSettings, results))? };
        Ok(__cordl_ret.into())
    }
    pub fn SetCameraBuffer(
        cam: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
        _cordl_type: crate::UnityEngine::VFX::VFXCameraBufferTypes,
        buffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                            crate::UnityEngine::VFX::VFXCameraBufferTypes,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture>,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "SetCameraBuffer"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetCameraBuffer",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (cam, _cordl_type, buffer, x, y, width, height))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn SetCameraBuffer_Injected(
        cam: crate::System::IntPtr,
        _cordl_type: crate::UnityEngine::VFX::VFXCameraBufferTypes,
        buffer: crate::System::IntPtr,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::System::IntPtr,
                            crate::UnityEngine::VFX::VFXCameraBufferTypes,
                            crate::System::IntPtr,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "SetCameraBuffer_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetCameraBuffer_Injected",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (cam, _cordl_type, buffer, x, y, width, height))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_fixedTimeStep() -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), f32, 0usize>("get_fixedTimeStep")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_fixedTimeStep",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_maxDeltaTime() -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), f32, 0usize>("get_maxDeltaTime")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_maxDeltaTime",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_maxScrubTime() -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), f32, 0usize>("get_maxScrubTime")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_maxScrubTime",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_runtimeResources() -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::UnityEngine::ScriptableObject>,
    > {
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
                                crate::UnityEngine::ScriptableObject,
                            >,
                            0usize,
                        >("get_runtimeResources")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_runtimeResources", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::ScriptableObject> =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_runtimeResources_Injected() -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), crate::System::IntPtr, 0usize>(
                            "get_runtimeResources_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_runtimeResources_Injected",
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
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXManager")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::VFX::VFXManager {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXManager")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::VFX::VFXManager {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
