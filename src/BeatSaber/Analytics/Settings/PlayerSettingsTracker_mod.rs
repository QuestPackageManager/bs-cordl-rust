#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PlayerSettingsTracker {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _sender: quest_hook::libil2cpp::Gc<
        crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
    >,
    pub _hasSnapshot: bool,
    pub _adaptiveSfx: bool,
    pub _advancedHud: bool,
    pub _arcVisibility: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _arcsHapticFeedback: bool,
    pub _autoRestart: bool,
    pub _environmentEffectsFilterDefaultPreset:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _environmentEffectsFilterExpertPlusPreset:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _headsetHapticIntensity: f32,
    pub _hideNoteSpawnEffect: bool,
    pub _leftHanded: bool,
    pub _noFailEffects: bool,
    pub _noTextsAndHuds: bool,
    pub _noteJumpDurationTypeSettings:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _noteJumpFixedDuration: f32,
    pub _noteJumpStartBeatOffset: f32,
    pub _playerHeight: f32,
    pub _reduceDebris: bool,
    pub _saberTrailIntensity: f32,
    pub _sfxVolume: f32,
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.Analytics.Settings";
    const CLASS_NAME: &'static str = "PlayerSettingsTracker";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.Analytics.Settings",
                "PlayerSettingsTracker",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.Analytics.Settings", "PlayerSettingsTracker"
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
#[cfg(feature = "BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
impl std::ops::Deref for crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
impl std::ops::DerefMut for crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
impl crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker {
    pub fn DiffAndSend(
        &mut self,
        s: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_method::<(quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::PlayerSpecificSettings,
                            >), (), quest_hook::libil2cpp::Void, 1usize>(
                                "DiffAndSend"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "DiffAndSend",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (s))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        sender: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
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
                        crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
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
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (sender))? };
        Ok(__cordl_object.into())
    }
    pub fn TakeSnapshot(
        &mut self,
        s: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_method::<(quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::PlayerSpecificSettings,
                            >), (), quest_hook::libil2cpp::Void, 1usize>(
                                "TakeSnapshot"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "TakeSnapshot",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (s))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        sender: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (sender))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
