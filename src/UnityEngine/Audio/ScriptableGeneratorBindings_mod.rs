#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableGeneratorBindings")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ScriptableGeneratorBindings {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableGeneratorBindings")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Audio::ScriptableGeneratorBindings {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Audio";
    const CLASS_NAME: &'static str = "ScriptableGeneratorBindings";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Audio",
                "ScriptableGeneratorBindings",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Audio", "ScriptableGeneratorBindings"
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
#[cfg(feature = "UnityEngine+Audio+ScriptableGeneratorBindings")]
impl std::ops::Deref for crate::UnityEngine::Audio::ScriptableGeneratorBindings {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+ScriptableGeneratorBindings")]
impl std::ops::DerefMut for crate::UnityEngine::Audio::ScriptableGeneratorBindings {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+ScriptableGeneratorBindings")]
impl crate::UnityEngine::Audio::ScriptableGeneratorBindings {
    pub fn InitializeGeneratorHandle(
        header: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        control: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nestedConfiguration: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "InitializeGeneratorHandle"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InitializeGeneratorHandle",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (header, control, nestedConfiguration, flags))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn InstantiateGeneratorFromObject(
        generatorObjectDefinition: quest_hook::libil2cpp::Gc<crate::UnityEngine::Object>,
        control: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Audio::ControlHeader>,
        runtimeHandle: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Audio::GeneratorInstance,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Object>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Audio::ControlHeader,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Audio::GeneratorInstance,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "InstantiateGeneratorFromObject",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InstantiateGeneratorFromObject",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked((), (generatorObjectDefinition, control, runtimeHandle))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn InternalInitializeGeneratorHandle(
        header: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        control: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        nestedConfiguration: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        flags: crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::UnityEngine::Audio::ProcessorInstance_InitializationFlags,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(
                            "InternalInitializeGeneratorHandle",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InternalInitializeGeneratorHandle",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked((), (header, control, nestedConfiguration, flags))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableGeneratorBindings")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::ScriptableGeneratorBindings
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableGeneratorBindings")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::ScriptableGeneratorBindings
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
