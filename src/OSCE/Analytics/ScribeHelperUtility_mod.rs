#[cfg(feature = "cordl_class_OSCE+Analytics+ScribeHelperUtility")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ScribeHelperUtility {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_OSCE+Analytics+ScribeHelperUtility")]
unsafe impl quest_hook::libil2cpp::Type for crate::OSCE::Analytics::ScribeHelperUtility {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "OSCE.Analytics";
    const CLASS_NAME: &'static str = "ScribeHelperUtility";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("OSCE.Analytics", "ScribeHelperUtility")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "OSCE.Analytics", "ScribeHelperUtility"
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
#[cfg(feature = "OSCE+Analytics+ScribeHelperUtility")]
impl std::ops::Deref for crate::OSCE::Analytics::ScribeHelperUtility {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "OSCE+Analytics+ScribeHelperUtility")]
impl std::ops::DerefMut for crate::OSCE::Analytics::ScribeHelperUtility {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "OSCE+Analytics+ScribeHelperUtility")]
impl crate::OSCE::Analytics::ScribeHelperUtility {
    pub const DOUBLE_TYPE_SCRIBE_KEY: &'static str = "double";
    pub const FLOAT_TYPE_SCRIBE_KEY: &'static str = "float";
    pub const INT_TYPE_SCRIBE_KEY: &'static str = "int";
    pub const STRING_TYPE_SCRIBE_KEY: &'static str = "normal";
    pub const STRING_VECTOR_SCRIBE_KEY: &'static str = "normvector";
}
#[cfg(feature = "cordl_class_OSCE+Analytics+ScribeHelperUtility")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::OSCE::Analytics::ScribeHelperUtility {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_OSCE+Analytics+ScribeHelperUtility")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::OSCE::Analytics::ScribeHelperUtility {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
