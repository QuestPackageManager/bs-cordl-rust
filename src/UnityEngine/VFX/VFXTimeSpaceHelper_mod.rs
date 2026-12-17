#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTimeSpaceHelper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct VFXTimeSpaceHelper {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTimeSpaceHelper")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.VFX";
    const CLASS_NAME: &'static str = "VFXTimeSpaceHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.VFX", "VFXTimeSpaceHelper")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.VFX", "VFXTimeSpaceHelper"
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
#[cfg(feature = "UnityEngine+VFX+VFXTimeSpaceHelper")]
impl std::ops::Deref for crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+VFXTimeSpaceHelper")]
impl std::ops::DerefMut for crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+VFXTimeSpaceHelper")]
impl crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    pub fn CollectClipEvents(
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffectControlClip>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::VFX::VisualEffectControlClip,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
                            >,
                        >, 1usize>("CollectClipEvents")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CollectClipEvents",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetEventNormalizedSpace_IEnumerable_1_f64_f64_2(
        space: crate::UnityEngine::VFX::PlayableTimeSpace,
        events: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        >,
        clipStart: f64,
        clipEnd: f64,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::VFX::PlayableTimeSpace,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::IEnumerable_1<
                                    crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
                                >,
                            >,
                            f64,
                            f64,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
                            >,
                        >, 4usize>("GetEventNormalizedSpace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEventNormalizedSpace",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (space, events, clipStart, clipEnd))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetEventNormalizedSpace_VisualEffectControlClip__cordl_bool1(
        space: crate::UnityEngine::VFX::PlayableTimeSpace,
        source: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffectControlClip>,
        clipEvents: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::VFX::PlayableTimeSpace,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::VisualEffectControlClip,
                            >,
                            bool,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
                            >,
                        >, 3usize>("GetEventNormalizedSpace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEventNormalizedSpace",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (space, source, clipEvents))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetEventNormalizedSpace_VisualEffectControlPlayableBehaviour0(
        space: crate::UnityEngine::VFX::PlayableTimeSpace,
        source: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::VFX::PlayableTimeSpace,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour,
                            >,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
                            >,
                        >, 2usize>("GetEventNormalizedSpace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEventNormalizedSpace",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (space, source))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetTimeInSpace(
        srcSpace: crate::UnityEngine::VFX::PlayableTimeSpace,
        srcTime: f64,
        dstSpace: crate::UnityEngine::VFX::PlayableTimeSpace,
        clipStart: f64,
        clipEnd: f64,
    ) -> quest_hook::libil2cpp::Result<f64> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::VFX::PlayableTimeSpace,
                            f64,
                            crate::UnityEngine::VFX::PlayableTimeSpace,
                            f64,
                            f64,
                        ), (), f64, 5usize>("GetTimeInSpace")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetTimeInSpace",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f64 = unsafe {
            cordl_method_info
                .invoke_unchecked((), (srcSpace, srcTime, dstSpace, clipStart, clipEnd))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTimeSpaceHelper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTimeSpaceHelper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::VFX::VFXTimeSpaceHelper {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
