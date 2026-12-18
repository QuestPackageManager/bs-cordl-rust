#[cfg(feature = "cordl_class_INetworkPacketSubSerializer_1")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct INetworkPacketSubSerializer_1<TData: quest_hook::libil2cpp::Type> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TData: std::marker::PhantomData<TData>,
}
#[cfg(feature = "cordl_class_INetworkPacketSubSerializer_1")]
unsafe impl<TData: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "INetworkPacketSubSerializer`1";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "INetworkPacketSubSerializer`1")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "INetworkPacketSubSerializer`1")
                })
                .make_generic::<(TData)>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "", "INetworkPacketSubSerializer`1"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "", "INetworkPacketSubSerializer`1"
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
#[cfg(feature = "INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type>
    crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    pub fn Deserialize(
        &mut self,
        reader: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::NetDataReader>,
        length: i32,
        data: TData,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TData: quest_hook::libil2cpp::Type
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
                    0u16, "Deserialize"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (reader, length, data))? };
        Ok(__cordl_ret.into())
    }
    pub fn HandlesType(
        &mut self,
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TData: quest_hook::libil2cpp::Type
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
                    2u16, "HandlesType"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (_cordl_type))? };
        Ok(__cordl_ret.into())
    }
    pub fn Serialize(
        &mut self,
        writer: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
        packet: quest_hook::libil2cpp::Gc<crate::LiteNetLib::Utils::INetSerializable>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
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
                    1u16, "Serialize"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (writer, packet))? };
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
#[cfg(feature = "cordl_class_INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type>
    AsRef<crate::GlobalNamespace::INetworkPacketProcessor_1<TData>>
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    fn as_ref(&self) -> &crate::GlobalNamespace::INetworkPacketProcessor_1<TData> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "INetworkPacketSubSerializer_1")]
impl<TData: quest_hook::libil2cpp::Type>
    AsMut<crate::GlobalNamespace::INetworkPacketProcessor_1<TData>>
    for crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>
{
    fn as_mut(&mut self) -> &mut crate::GlobalNamespace::INetworkPacketProcessor_1<TData> {
        unsafe { std::mem::transmute(self) }
    }
}
