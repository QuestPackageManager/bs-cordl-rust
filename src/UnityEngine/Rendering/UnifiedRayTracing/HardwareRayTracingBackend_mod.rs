#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct HardwareRayTracingBackend {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub m_Resources: quest_hook::libil2cpp::Gc<
        crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources,
    >,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.UnifiedRayTracing";
    const CLASS_NAME: &'static str = "HardwareRayTracingBackend";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.UnifiedRayTracing",
                "HardwareRayTracingBackend",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.UnifiedRayTracing", "HardwareRayTracingBackend"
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
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl std::ops::Deref
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl std::ops::DerefMut
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend {
    pub fn CreateAccelerationStructure(
        &mut self,
        options: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions,
        >,
        counter: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::AccelerationStructureOptions,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::Rendering::UnifiedRayTracing::ReferenceCounter,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
                            >,
                            2usize,
                        >("CreateAccelerationStructure")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateAccelerationStructure", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (options, counter))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateRayTracingShader(
        &mut self,
        shader: quest_hook::libil2cpp::Gc<crate::UnityEngine::Object>,
        kernelName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        dispatchBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Object>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
                        >, 3usize>("CreateRayTracingShader")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateRayTracingShader",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        > = unsafe {
            cordl_method_info.invoke_unchecked(self, (shader, kernelName, dispatchBuffer))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetRequiredTraceScratchBufferSizeInBytes(
        &mut self,
        width: u32,
        height: u32,
        depth: u32,
    ) -> quest_hook::libil2cpp::Result<u64> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(u32, u32, u32), (), u64, 3usize>(
                            "GetRequiredTraceScratchBufferSizeInBytes",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetRequiredTraceScratchBufferSizeInBytes",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u64 =
            unsafe { cordl_method_info.invoke_unchecked(self, (width, height, depth))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        resources: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources,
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
                        crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources,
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
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (resources))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        resources: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources,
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
            unsafe { cordl_method_info.invoke_unchecked(self, (resources))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl AsRef<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    fn as_ref(&self) -> &crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+HardwareRayTracingBackend")]
impl AsMut<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::HardwareRayTracingBackend
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingBackend {
        unsafe { std::mem::transmute(self) }
    }
}
