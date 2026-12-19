#[cfg(feature = "cordl_class_UnityEngine+GridLayout")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GridLayout {
    __cordl_parent: crate::UnityEngine::Behaviour,
}
#[cfg(feature = "cordl_class_UnityEngine+GridLayout")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::GridLayout {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine";
    const CLASS_NAME: &'static str = "GridLayout";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine", "GridLayout")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "UnityEngine", "GridLayout"))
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
#[cfg(feature = "UnityEngine+GridLayout")]
impl std::ops::Deref for crate::UnityEngine::GridLayout {
    type Target = crate::UnityEngine::Behaviour;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+GridLayout")]
impl std::ops::DerefMut for crate::UnityEngine::GridLayout {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+GridLayout")]
impl crate::UnityEngine::GridLayout {}
#[cfg(feature = "cordl_class_UnityEngine+GridLayout")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::GridLayout {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GridLayout")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::GridLayout {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
