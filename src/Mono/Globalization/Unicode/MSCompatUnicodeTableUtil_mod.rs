#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MSCompatUnicodeTableUtil {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Mono.Globalization.Unicode";
    const CLASS_NAME: &'static str = "MSCompatUnicodeTableUtil";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Mono.Globalization.Unicode",
                "MSCompatUnicodeTableUtil",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Mono.Globalization.Unicode", "MSCompatUnicodeTableUtil"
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
#[cfg(feature = "Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
impl std::ops::Deref for crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
impl std::ops::DerefMut for crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
impl crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil {}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+MSCompatUnicodeTableUtil")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Mono::Globalization::Unicode::MSCompatUnicodeTableUtil
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
