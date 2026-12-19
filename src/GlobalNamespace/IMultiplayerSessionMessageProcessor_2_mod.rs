#[cfg(feature = "cordl_class_IMultiplayerSessionMessageProcessor_2")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IMultiplayerSessionMessageProcessor_2<
    TMessageType: quest_hook::libil2cpp::Type,
    TConnectedPlayer: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TMessageType: std::marker::PhantomData<TMessageType>,
    __cordl_phantom_TConnectedPlayer: std::marker::PhantomData<TConnectedPlayer>,
}
#[cfg(feature = "cordl_class_IMultiplayerSessionMessageProcessor_2")]
unsafe impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        TMessageType,
        TConnectedPlayer,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "IMultiplayerSessionMessageProcessor`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "IMultiplayerSessionMessageProcessor`2")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "IMultiplayerSessionMessageProcessor`2"
                    )
                })
                .make_generic::<(TMessageType, TConnectedPlayer)>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "", "IMultiplayerSessionMessageProcessor`2"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "", "IMultiplayerSessionMessageProcessor`2"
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
#[cfg(feature = "IMultiplayerSessionMessageProcessor_2")]
impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    std::ops::Deref
    for crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        TMessageType,
        TConnectedPlayer,
    >
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "IMultiplayerSessionMessageProcessor_2")]
impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    std::ops::DerefMut
    for crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        TMessageType,
        TConnectedPlayer,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "IMultiplayerSessionMessageProcessor_2")]
impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>
{
    pub fn RegisterCallback<T>(
        &mut self,
        serializerType: TMessageType,
        callback: quest_hook::libil2cpp::Gc<crate::System::Action_2<T, TConnectedPlayer>>,
        constructor: quest_hook::libil2cpp::Gc<crate::System::Func_1<T>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TMessageType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayer: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T: quest_hook::libil2cpp::Type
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
                    0u16, "RegisterCallback"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method
            .make_generic::<(T)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic method {}: {e:?}",
                    "RegisterCallback"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic method instantiation returned no method for {}",
                    "RegisterCallback"
                )
            });
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (serializerType, callback, constructor))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn RegisterSerializer(
        &mut self,
        serializerType: TMessageType,
        subSerializer: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TMessageType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayer: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 2u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    2u16, "RegisterSerializer"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (serializerType, subSerializer))? };
        Ok(__cordl_ret.into())
    }
    pub fn UnregisterCallback<T>(
        &mut self,
        serializerType: TMessageType,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TMessageType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayer: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    1u16, "UnregisterCallback"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method
            .make_generic::<(T)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic method {}: {e:?}",
                    "UnregisterCallback"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic method instantiation returned no method for {}",
                    "UnregisterCallback"
                )
            });
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (serializerType))? };
        Ok(__cordl_ret.into())
    }
    pub fn UnregisterSerializer(
        &mut self,
        serializerType: TMessageType,
        subSerializer: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TMessageType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TConnectedPlayer: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    3u16, "UnregisterSerializer"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (serializerType, subSerializer))? };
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
#[cfg(feature = "cordl_class_IMultiplayerSessionMessageProcessor_2")]
impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        TMessageType,
        TConnectedPlayer,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_IMultiplayerSessionMessageProcessor_2")]
impl<TMessageType: quest_hook::libil2cpp::Type, TConnectedPlayer: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<
        TMessageType,
        TConnectedPlayer,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
