#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputFeatureNames")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InputFeatureNames {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputFeatureNames")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::InputSystem::InputFeatureNames {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.InputSystem";
    const CLASS_NAME: &'static str = "InputFeatureNames";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.InputSystem", "InputFeatureNames")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.InputSystem", "InputFeatureNames"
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
#[cfg(feature = "UnityEngine+InputSystem+InputFeatureNames")]
impl std::ops::Deref for crate::UnityEngine::InputSystem::InputFeatureNames {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+InputSystem+InputFeatureNames")]
impl std::ops::DerefMut for crate::UnityEngine::InputSystem::InputFeatureNames {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+InputSystem+InputFeatureNames")]
impl crate::UnityEngine::InputSystem::InputFeatureNames {
    pub const kDisableUnityRemoteSupport: &'static str = "DISABLE_UNITY_REMOTE_SUPPORT";
    pub const kParanoidReadValueCachingChecks: &'static str = "PARANOID_READ_VALUE_CACHING_CHECKS";
    pub const kRunPlayerUpdatesInEditMode: &'static str = "RUN_PLAYER_UPDATES_IN_EDIT_MODE";
    pub const kUseIMGUIEditorForAssets: &'static str = "USE_IMGUI_EDITOR_FOR_ASSETS";
    pub const kUseOptimizedControls: &'static str = "USE_OPTIMIZED_CONTROLS";
    pub const kUseReadValueCaching: &'static str = "USE_READ_VALUE_CACHING";
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputFeatureNames")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::InputSystem::InputFeatureNames
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputFeatureNames")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::InputSystem::InputFeatureNames
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
