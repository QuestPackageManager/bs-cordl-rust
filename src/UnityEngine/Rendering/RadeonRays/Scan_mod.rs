#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Scan")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct Scan {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub shaderScan: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeShader>,
    pub kernelScan: i32,
    pub shaderReduce: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeShader>,
    pub kernelReduce: i32,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Scan")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::RadeonRays::Scan {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.RadeonRays";
    const CLASS_NAME: &'static str = "Scan";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.Rendering.RadeonRays", "Scan")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.Rendering.RadeonRays", "Scan"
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
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+Scan")]
impl std::ops::Deref for crate::UnityEngine::Rendering::RadeonRays::Scan {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+Scan")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::RadeonRays::Scan {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+Scan")]
impl crate::UnityEngine::Rendering::RadeonRays::Scan {
    pub const kGroupSize: u32 = 256u32;
    pub const kKeysPerGroup: u32 = 1024u32;
    pub const kKeysPerThread: u32 = 4u32;
    pub fn Execute(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        buffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        inputKeysOffset: u32,
        outputKeysOffset: u32,
        scratchDataOffset: u32,
        _cordl_size: u32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
                            u32,
                            u32,
                            u32,
                            u32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "Execute"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Execute",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    cmd,
                    buffer,
                    inputKeysOffset,
                    outputKeysOffset,
                    scratchDataOffset,
                    _cordl_size,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetScratchDataSizeInDwords(_cordl_size: u32) -> quest_hook::libil2cpp::Result<u64> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(u32), (), u64, 1usize>("GetScratchDataSizeInDwords")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetScratchDataSizeInDwords",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u64 = unsafe { cordl_method_info.invoke_unchecked((), (_cordl_size))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        shaders: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(quest_hook::libil2cpp::Gc<
                        crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
                    >), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (shaders))? };
        Ok(__cordl_object.into())
    }
    pub fn SetState(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        shader: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeShader>,
        kernelIndex: i32,
        _cordl_size: u32,
        buffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        inputKeysOffset: u32,
        scratchDataOffset: u32,
        outputKeysOffset: u32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeShader>,
                            i32,
                            u32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
                            u32,
                            u32,
                            u32,
                        ), (), quest_hook::libil2cpp::Void, 8usize>(
                            "SetState"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetState",
                                8usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    cmd,
                    shader,
                    kernelIndex,
                    _cordl_size,
                    buffer,
                    inputKeysOffset,
                    scratchDataOffset,
                    outputKeysOffset,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        shaders: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (shaders))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Scan")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::Scan
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Scan")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::Scan
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
