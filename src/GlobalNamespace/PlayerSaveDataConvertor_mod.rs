#[cfg(feature = "cordl_class_PlayerSaveDataConvertor")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PlayerSaveDataConvertor {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_PlayerSaveDataConvertor")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::PlayerSaveDataConvertor {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "PlayerSaveDataConvertor";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "PlayerSaveDataConvertor")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "PlayerSaveDataConvertor"))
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
#[cfg(feature = "PlayerSaveDataConvertor")]
impl std::ops::Deref for crate::GlobalNamespace::PlayerSaveDataConvertor {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "PlayerSaveDataConvertor")]
impl std::ops::DerefMut for crate::GlobalNamespace::PlayerSaveDataConvertor {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "PlayerSaveDataConvertor")]
impl crate::GlobalNamespace::PlayerSaveDataConvertor {
    pub fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData2(
        saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::ArcVisibilityType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData),
                            (),
                            crate::GlobalNamespace::ArcVisibilityType,
                            1usize,
                        >("GetRuntimeData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetRuntimeData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::ArcVisibilityType =
            unsafe { cordl_method_info.invoke_unchecked((), (saveData))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData0(
        saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::EnvironmentEffectsFilterPreset> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData),
                            (),
                            crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
                            1usize,
                        >("GetRuntimeData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetRuntimeData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::EnvironmentEffectsFilterPreset =
            unsafe { cordl_method_info.invoke_unchecked((), (saveData))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData1(
        saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::NoteJumpDurationTypeSettings> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData),
                            (),
                            crate::GlobalNamespace::NoteJumpDurationTypeSettings,
                            1usize,
                        >("GetRuntimeData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetRuntimeData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::NoteJumpDurationTypeSettings =
            unsafe { cordl_method_info.invoke_unchecked((), (saveData))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetSaveData_ArcVisibilityType2(
        data: crate::GlobalNamespace::ArcVisibilityType,
    ) -> quest_hook::libil2cpp::Result<
        crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::ArcVisibilityType),
                            (),
                            crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData,
                            1usize,
                        >("GetSaveData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetSaveData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData = unsafe {
            cordl_method_info.invoke_unchecked((), (data))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetSaveData_EnvironmentEffectsFilterPreset0(
        data: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
    ) -> quest_hook::libil2cpp::Result<
        crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData,
    >{
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::EnvironmentEffectsFilterPreset),
                            (),
                            crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData,
                            1usize,
                        >("GetSaveData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetSaveData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData = unsafe {
            cordl_method_info.invoke_unchecked((), (data))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetSaveData_NoteJumpDurationTypeSettings1(
        data: crate::GlobalNamespace::NoteJumpDurationTypeSettings,
    ) -> quest_hook::libil2cpp::Result<
        crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData,
    >{
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::NoteJumpDurationTypeSettings),
                            (),
                            crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData,
                            1usize,
                        >("GetSaveData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetSaveData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData = unsafe {
            cordl_method_info.invoke_unchecked((), (data))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataConvertor")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PlayerSaveDataConvertor
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_PlayerSaveDataConvertor")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PlayerSaveDataConvertor
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
