#[cfg(feature = "cordl_class_System+ServiceModel+Internals+LocalAppContextSwitches")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LocalAppContextSwitches {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_System+ServiceModel+Internals+LocalAppContextSwitches")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::ServiceModel::Internals::LocalAppContextSwitches
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.ServiceModel.Internals";
    const CLASS_NAME: &'static str = "LocalAppContextSwitches";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.ServiceModel.Internals",
                "LocalAppContextSwitches",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.ServiceModel.Internals", "LocalAppContextSwitches"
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
#[cfg(feature = "System+ServiceModel+Internals+LocalAppContextSwitches")]
impl std::ops::Deref for crate::System::ServiceModel::Internals::LocalAppContextSwitches {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+ServiceModel+Internals+LocalAppContextSwitches")]
impl std::ops::DerefMut for crate::System::ServiceModel::Internals::LocalAppContextSwitches {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+ServiceModel+Internals+LocalAppContextSwitches")]
impl crate::System::ServiceModel::Internals::LocalAppContextSwitches {}
#[cfg(feature = "cordl_class_System+ServiceModel+Internals+LocalAppContextSwitches")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::ServiceModel::Internals::LocalAppContextSwitches
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+ServiceModel+Internals+LocalAppContextSwitches")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::ServiceModel::Internals::LocalAppContextSwitches
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
