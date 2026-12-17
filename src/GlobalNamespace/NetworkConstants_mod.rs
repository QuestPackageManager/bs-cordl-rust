#[cfg(feature = "cordl_class_NetworkConstants")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct NetworkConstants {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_NetworkConstants")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::NetworkConstants {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "NetworkConstants";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "NetworkConstants")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "NetworkConstants"))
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
#[cfg(feature = "NetworkConstants")]
impl std::ops::Deref for crate::GlobalNamespace::NetworkConstants {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "NetworkConstants")]
impl std::ops::DerefMut for crate::GlobalNamespace::NetworkConstants {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "NetworkConstants")]
impl crate::GlobalNamespace::NetworkConstants {
    pub const backgroundedState: &'static str = "backgrounded";
    pub const kProtocolVersion: u32 = 9u32;
    pub const playerState: &'static str = "player";
    pub const spectatingState: &'static str = "spectating";
    pub const terminatingState: &'static str = "terminating";
}
#[cfg(feature = "cordl_class_NetworkConstants")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::NetworkConstants {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_NetworkConstants")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::NetworkConstants {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
