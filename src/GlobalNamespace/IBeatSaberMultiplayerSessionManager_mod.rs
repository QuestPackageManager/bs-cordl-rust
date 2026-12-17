#[cfg(feature = "cordl_class_IBeatSaberMultiplayerSessionManager")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IBeatSaberMultiplayerSessionManager {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_IBeatSaberMultiplayerSessionManager")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "IBeatSaberMultiplayerSessionManager";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "IBeatSaberMultiplayerSessionManager")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "IBeatSaberMultiplayerSessionManager"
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
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl std::ops::Deref for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl std::ops::DerefMut for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager {
    pub fn add_playerAvatarChangedEvent(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "add_playerAvatarChangedEvent"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn add_playerControllerDataChangedEvent(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 2u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    2u16, "add_playerControllerDataChangedEvent"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn remove_playerAvatarChangedEvent(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    1u16, "remove_playerAvatarChangedEvent"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn remove_playerControllerDataChangedEvent(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    3u16, "remove_playerControllerDataChangedEvent"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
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
#[cfg(feature = "cordl_class_IBeatSaberMultiplayerSessionManager")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_IBeatSaberMultiplayerSessionManager")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsRef<
        crate::GlobalNamespace::IMultiplayerSessionManager_1<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_ref(
        &self,
    ) -> &crate::GlobalNamespace::IMultiplayerSessionManager_1<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsMut<
        crate::GlobalNamespace::IMultiplayerSessionManager_1<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::GlobalNamespace::IMultiplayerSessionManager_1<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsRef<
        crate::GlobalNamespace::IMultiplayerSessionManager_4<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>,
            crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_ref(
        &self,
    ) -> &crate::GlobalNamespace::IMultiplayerSessionManager_4<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>,
        crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsMut<
        crate::GlobalNamespace::IMultiplayerSessionManager_4<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>,
            crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::GlobalNamespace::IMultiplayerSessionManager_4<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>,
        crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsRef<
        crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
            crate::GlobalNamespace::NetworkMessageType,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_ref(
        &self,
    ) -> &crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        crate::GlobalNamespace::NetworkMessageType,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IBeatSaberMultiplayerSessionManager")]
impl
    AsMut<
        crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
            crate::GlobalNamespace::NetworkMessageType,
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        >,
    > for crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        crate::GlobalNamespace::NetworkMessageType,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
