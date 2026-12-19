#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+FunctionalLogger")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FunctionalLogger {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+FunctionalLogger")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatGames::Analytics::Events::FunctionalLogger {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatGames.Analytics.Events";
    const CLASS_NAME: &'static str = "FunctionalLogger";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatGames.Analytics.Events",
                "FunctionalLogger",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatGames.Analytics.Events", "FunctionalLogger"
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
#[cfg(feature = "BeatGames+Analytics+Events+FunctionalLogger")]
impl std::ops::Deref for crate::BeatGames::Analytics::Events::FunctionalLogger {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatGames+Analytics+Events+FunctionalLogger")]
impl std::ops::DerefMut for crate::BeatGames::Analytics::Events::FunctionalLogger {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatGames+Analytics+Events+FunctionalLogger")]
impl crate::BeatGames::Analytics::Events::FunctionalLogger {}
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+FunctionalLogger")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatGames::Analytics::Events::FunctionalLogger
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+FunctionalLogger")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatGames::Analytics::Events::FunctionalLogger
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
