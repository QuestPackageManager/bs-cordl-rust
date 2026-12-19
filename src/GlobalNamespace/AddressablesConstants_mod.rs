#[cfg(feature = "cordl_class_AddressablesConstants")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AddressablesConstants {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_AddressablesConstants")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::AddressablesConstants {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "AddressablesConstants";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "AddressablesConstants")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "AddressablesConstants"))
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
#[cfg(feature = "AddressablesConstants")]
impl std::ops::Deref for crate::GlobalNamespace::AddressablesConstants {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "AddressablesConstants")]
impl std::ops::DerefMut for crate::GlobalNamespace::AddressablesConstants {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "AddressablesConstants")]
impl crate::GlobalNamespace::AddressablesConstants {
    pub const kAllBeatmapCharacteristicsCollectionKey: &'static str =
        "AllBeatmapCharacteristicsCollection";
    pub const kAvatarAdapterInstallerLabel: &'static str = "AvatarAdapterInstaller";
    pub const kColorSchemeLabel: &'static str = "ColorScheme";
    pub const kEnvironmentInfoLabel: &'static str = "EnvironmentInfo";
    pub const kEnvironmentTracksDefinitionLabel: &'static str = "EnvironmentTracksDefinition";
    pub const kGameCreditsLabel: &'static str = "GameCredits";
    pub const kGameDlcProductLabel: &'static str = "GameDlcProduct";
    pub const kMusicPackCreditsLabel: &'static str = "MusicPackCredits";
    pub const kPackDefinitionLabelKey: &'static str = "PackDefinition";
    pub const kResultEnvironmentKey: &'static str = "ResultEnvironment";
}
#[cfg(feature = "cordl_class_AddressablesConstants")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::AddressablesConstants {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_AddressablesConstants")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::AddressablesConstants {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
