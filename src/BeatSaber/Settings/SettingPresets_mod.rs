#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingPresets")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct SettingPresets {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingPresets")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatSaber::Settings::SettingPresets {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.Settings";
    const CLASS_NAME: &'static str = "SettingPresets";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("BeatSaber.Settings", "SettingPresets")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "BeatSaber.Settings", "SettingPresets"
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
#[cfg(feature = "BeatSaber+Settings+SettingPresets")]
impl std::ops::Deref for crate::BeatSaber::Settings::SettingPresets {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Settings+SettingPresets")]
impl std::ops::DerefMut for crate::BeatSaber::Settings::SettingPresets {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Settings+SettingPresets")]
impl crate::BeatSaber::Settings::SettingPresets {
    pub fn DefaultAudioSettingsWithLatency(
        latency: f32,
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::AudioSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (f32),
                            (),
                            crate::BeatSaber::Settings::AudioSettings,
                            1usize,
                        >("DefaultAudioSettingsWithLatency")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultAudioSettingsWithLatency", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::AudioSettings =
            unsafe { cordl_method_info.invoke_unchecked((), (latency))? };
        Ok(__cordl_ret.into())
    }
    pub fn DefaultControllerSettings(
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::ControllerSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::BeatSaber::Settings::ControllerSettings,
                            0usize,
                        >("DefaultControllerSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultControllerSettings", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::ControllerSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn DefaultMiscSettings(
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::MiscSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::BeatSaber::Settings::MiscSettings,
                            0usize,
                        >("DefaultMiscSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultMiscSettings", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::MiscSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn DefaultQuestSettings(
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::QuestSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::BeatSaber::Settings::QuestSettings,
                            0usize,
                        >("DefaultQuestSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultQuestSettings", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::QuestSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn DefaultSmoothCameraSettings(
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::SmoothCameraSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::BeatSaber::Settings::SmoothCameraSettings,
                            0usize,
                        >("DefaultSmoothCameraSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultSmoothCameraSettings", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::SmoothCameraSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn DefaultWindowSettings(
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::Settings::WindowSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::BeatSaber::Settings::WindowSettings,
                            0usize,
                        >("DefaultWindowSettings")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DefaultWindowSettings", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatSaber::Settings::WindowSettings =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingPresets")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::Settings::SettingPresets {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingPresets")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::Settings::SettingPresets {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
