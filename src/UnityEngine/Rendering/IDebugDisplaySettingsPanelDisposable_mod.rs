#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IDebugDisplaySettingsPanelDisposable {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "IDebugDisplaySettingsPanelDisposable";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "IDebugDisplaySettingsPanelDisposable",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "IDebugDisplaySettingsPanelDisposable"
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
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl std::ops::Deref for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable {
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsRef<crate::System::IDisposable>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsMut<crate::System::IDisposable>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsRef<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_ref(&self) -> &crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
impl AsMut<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel>
    for crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel {
        unsafe { std::mem::transmute(self) }
    }
}
