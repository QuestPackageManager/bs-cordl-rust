#[cfg(feature = "cordl_class_UnityEngine+Tilemaps+Tilemap")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct Tilemap {
    __cordl_parent: crate::UnityEngine::GridLayout,
}
#[cfg(feature = "cordl_class_UnityEngine+Tilemaps+Tilemap")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Tilemaps::Tilemap {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Tilemaps";
    const CLASS_NAME: &'static str = "Tilemap";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.Tilemaps", "Tilemap")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "UnityEngine.Tilemaps", "Tilemap")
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
#[cfg(feature = "UnityEngine+Tilemaps+Tilemap")]
impl std::ops::Deref for crate::UnityEngine::Tilemaps::Tilemap {
    type Target = crate::UnityEngine::GridLayout;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Tilemaps+Tilemap")]
impl std::ops::DerefMut for crate::UnityEngine::Tilemaps::Tilemap {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Tilemaps+Tilemap")]
impl crate::UnityEngine::Tilemaps::Tilemap {}
#[cfg(feature = "cordl_class_UnityEngine+Tilemaps+Tilemap")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::Tilemaps::Tilemap {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Tilemaps+Tilemap")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::Tilemaps::Tilemap {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
