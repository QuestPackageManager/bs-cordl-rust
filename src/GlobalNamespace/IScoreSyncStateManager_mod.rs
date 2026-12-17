#[cfg(feature = "cordl_class_IScoreSyncStateManager")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IScoreSyncStateManager {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_IScoreSyncStateManager")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::IScoreSyncStateManager {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "IScoreSyncStateManager";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "IScoreSyncStateManager")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "IScoreSyncStateManager"))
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
#[cfg(feature = "IScoreSyncStateManager")]
impl std::ops::Deref for crate::GlobalNamespace::IScoreSyncStateManager {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "IScoreSyncStateManager")]
impl std::ops::DerefMut for crate::GlobalNamespace::IScoreSyncStateManager {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "IScoreSyncStateManager")]
impl crate::GlobalNamespace::IScoreSyncStateManager {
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
#[cfg(feature = "cordl_class_IScoreSyncStateManager")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::IScoreSyncStateManager {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_IScoreSyncStateManager")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::IScoreSyncStateManager {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "IScoreSyncStateManager")]
impl
    AsRef<
        crate::GlobalNamespace::IScoreSyncStateManager_5<
            crate::GlobalNamespace::StandardScoreSyncState,
            crate::GlobalNamespace::StandardScoreSyncState_Score,
            i32,
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardScoreSyncStateNetSerializable,
            >,
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable,
            >,
        >,
    > for crate::GlobalNamespace::IScoreSyncStateManager
{
    fn as_ref(
        &self,
    ) -> &crate::GlobalNamespace::IScoreSyncStateManager_5<
        crate::GlobalNamespace::StandardScoreSyncState,
        crate::GlobalNamespace::StandardScoreSyncState_Score,
        i32,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>,
        quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable,
        >,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IScoreSyncStateManager")]
impl
    AsMut<
        crate::GlobalNamespace::IScoreSyncStateManager_5<
            crate::GlobalNamespace::StandardScoreSyncState,
            crate::GlobalNamespace::StandardScoreSyncState_Score,
            i32,
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardScoreSyncStateNetSerializable,
            >,
            quest_hook::libil2cpp::Gc<
                crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable,
            >,
        >,
    > for crate::GlobalNamespace::IScoreSyncStateManager
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::GlobalNamespace::IScoreSyncStateManager_5<
        crate::GlobalNamespace::StandardScoreSyncState,
        crate::GlobalNamespace::StandardScoreSyncState_Score,
        i32,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>,
        quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable,
        >,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
