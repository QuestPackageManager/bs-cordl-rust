#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBag_3")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IDictionaryPropertyBag_3<
    TDictionary: quest_hook::libil2cpp::Type,
    TKey: quest_hook::libil2cpp::Type,
    TValue: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TDictionary: std::marker::PhantomData<TDictionary>,
    __cordl_phantom_TKey: std::marker::PhantomData<TKey>,
    __cordl_phantom_TValue: std::marker::PhantomData<TValue>,
}
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBag_3")]
unsafe impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > quest_hook::libil2cpp::Type
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Properties";
    const CLASS_NAME: &'static str = "IDictionaryPropertyBag`3";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Unity.Properties", "IDictionaryPropertyBag`3")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Unity.Properties", "IDictionaryPropertyBag`3"
                    )
                })
                .make_generic::<(TDictionary, TKey, TValue)>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "Unity.Properties", "IDictionaryPropertyBag`3"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "Unity.Properties", "IDictionaryPropertyBag`3"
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
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > std::ops::Deref
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > std::ops::DerefMut
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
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
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsRef<crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(&self) -> &crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsMut<crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    >
    AsRef<
        crate::Unity::Properties::ICollectionPropertyBag_2<
            TDictionary,
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    > for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(
        &self,
    ) -> &crate::Unity::Properties::ICollectionPropertyBag_2<
        TDictionary,
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    >
    AsMut<
        crate::Unity::Properties::ICollectionPropertyBag_2<
            TDictionary,
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    > for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::ICollectionPropertyBag_2<
        TDictionary,
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsRef<crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(&self) -> &crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsMut<crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    >
    AsRef<
        crate::Unity::Properties::IKeyedProperties_2<
            TDictionary,
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    > for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(
        &self,
    ) -> &crate::Unity::Properties::IKeyedProperties_2<
        TDictionary,
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    >
    AsMut<
        crate::Unity::Properties::IKeyedProperties_2<
            TDictionary,
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    > for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::IKeyedProperties_2<
        TDictionary,
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsRef<crate::Unity::Properties::IPropertyBag>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(&self) -> &crate::Unity::Properties::IPropertyBag {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsMut<crate::Unity::Properties::IPropertyBag>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::IPropertyBag {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsRef<crate::Unity::Properties::IPropertyBag_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_ref(&self) -> &crate::Unity::Properties::IPropertyBag_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+IDictionaryPropertyBag_3")]
impl<
        TDictionary: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TValue: quest_hook::libil2cpp::Type,
    > AsMut<crate::Unity::Properties::IPropertyBag_1<TDictionary>>
    for crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::IPropertyBag_1<TDictionary> {
        unsafe { std::mem::transmute(self) }
    }
}
