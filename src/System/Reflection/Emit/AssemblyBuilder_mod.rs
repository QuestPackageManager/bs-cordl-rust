#[cfg(feature = "cordl_class_System+Reflection+Emit+AssemblyBuilder")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AssemblyBuilder {
    __cordl_parent: crate::System::Reflection::Assembly,
}
#[cfg(feature = "cordl_class_System+Reflection+Emit+AssemblyBuilder")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Reflection::Emit::AssemblyBuilder {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Reflection.Emit";
    const CLASS_NAME: &'static str = "AssemblyBuilder";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Reflection.Emit", "AssemblyBuilder")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "System.Reflection.Emit", "AssemblyBuilder"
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
#[cfg(feature = "System+Reflection+Emit+AssemblyBuilder")]
impl std::ops::Deref for crate::System::Reflection::Emit::AssemblyBuilder {
    type Target = crate::System::Reflection::Assembly;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Reflection+Emit+AssemblyBuilder")]
impl std::ops::DerefMut for crate::System::Reflection::Emit::AssemblyBuilder {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Reflection+Emit+AssemblyBuilder")]
impl crate::System::Reflection::Emit::AssemblyBuilder {}
#[cfg(feature = "cordl_class_System+Reflection+Emit+AssemblyBuilder")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Reflection::Emit::AssemblyBuilder
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Reflection+Emit+AssemblyBuilder")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Reflection::Emit::AssemblyBuilder
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
