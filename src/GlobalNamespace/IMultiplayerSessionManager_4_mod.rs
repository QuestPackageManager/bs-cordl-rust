#[cfg(feature = "cordl_class_IMultiplayerSessionManager_4")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IMultiplayerSessionManager_4<
    TConnectedPlayerManager: quest_hook::libil2cpp::Type,
    TConnectedPlayer: quest_hook::libil2cpp::Type,
    TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
    TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TConnectedPlayerManager: std::marker::PhantomData<TConnectedPlayerManager>,
    __cordl_phantom_TConnectedPlayer: std::marker::PhantomData<TConnectedPlayer>,
    __cordl_phantom_TConnectedPlayerImpl: std::marker::PhantomData<TConnectedPlayerImpl>,
    __cordl_phantom_TGameSpecificIdentityData: std::marker::PhantomData<TGameSpecificIdentityData>,
}
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_4")]
unsafe impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "IMultiplayerSessionManager`4";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "IMultiplayerSessionManager`4")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "IMultiplayerSessionManager`4")
                })
                .make_generic::<(
                    TConnectedPlayerManager,
                    TConnectedPlayer,
                    TConnectedPlayerImpl,
                    TGameSpecificIdentityData,
                )>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "", "IMultiplayerSessionManager`4"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "", "IMultiplayerSessionManager`4"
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
#[cfg(feature = "IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > std::ops::Deref
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > std::ops::DerefMut
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    >
    crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    pub fn StartSession(
        &mut self,
        connectedPlayerManager: TConnectedPlayerManager,
        multiplayerSessionInitializer: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<
                TConnectedPlayer,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TConnectedPlayerManager: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayer: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "StartSession"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (connectedPlayerManager, multiplayerSessionInitializer),
            )?
        };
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
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > AsRef<crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>>
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    fn as_ref(&self) -> &crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "IMultiplayerSessionManager_4")]
impl<
        TConnectedPlayerManager: quest_hook::libil2cpp::Type,
        TConnectedPlayer: quest_hook::libil2cpp::Type,
        TConnectedPlayerImpl: quest_hook::libil2cpp::Type,
        TGameSpecificIdentityData: quest_hook::libil2cpp::Type,
    > AsMut<crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>>
    for crate::GlobalNamespace::IMultiplayerSessionManager_4<
        TConnectedPlayerManager,
        TConnectedPlayer,
        TConnectedPlayerImpl,
        TGameSpecificIdentityData,
    >
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer> {
        unsafe { std::mem::transmute(self) }
    }
}
