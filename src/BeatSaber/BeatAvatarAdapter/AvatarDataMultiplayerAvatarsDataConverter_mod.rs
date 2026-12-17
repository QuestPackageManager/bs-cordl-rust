#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AvatarDataMultiplayerAvatarsDataConverter {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.BeatAvatarAdapter";
    const CLASS_NAME: &'static str = "AvatarDataMultiplayerAvatarsDataConverter";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.BeatAvatarAdapter",
                "AvatarDataMultiplayerAvatarsDataConverter",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.BeatAvatarAdapter", "AvatarDataMultiplayerAvatarsDataConverter"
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
#[cfg(feature = "BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter")]
impl std::ops::Deref
    for crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter")]
impl std::ops::DerefMut
    for crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter")]
impl crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter {
    pub fn CreateAvatarData(
        multiplayerAvatarsData: crate::GlobalNamespace::MultiplayerAvatarData,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::MultiplayerAvatarData),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::BeatAvatarSDK::AvatarData,
                            >,
                            1usize,
                        >("CreateAvatarData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateAvatarData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData> =
            unsafe { cordl_method_info.invoke_unchecked((), (multiplayerAvatarsData))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateMultiplayerAvatarsData(
        avatarData: quest_hook::libil2cpp::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::MultiplayerAvatarData> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::BeatAvatarSDK::AvatarData,
                            >),
                            (),
                            crate::GlobalNamespace::MultiplayerAvatarData,
                            1usize,
                        >("CreateMultiplayerAvatarsData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateMultiplayerAvatarsData", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::MultiplayerAvatarData =
            unsafe { cordl_method_info.invoke_unchecked((), (avatarData))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::BeatAvatarAdapter::AvatarDataMultiplayerAvatarsDataConverter
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
