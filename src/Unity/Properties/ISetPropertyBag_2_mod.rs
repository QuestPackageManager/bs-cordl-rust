#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBag_2")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct ISetPropertyBag_2<
    TSet: quest_hook::libil2cpp::Type,
    TElement: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TSet: std::marker::PhantomData<TSet>,
    __cordl_phantom_TElement: std::marker::PhantomData<TElement>,
}
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBag_2")]
unsafe impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Properties";
    const CLASS_NAME: &'static str = "ISetPropertyBag`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Unity.Properties", "ISetPropertyBag`2")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Unity.Properties", "ISetPropertyBag`2"
                    )
                })
                .make_generic::<(TSet, TElement)>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "Unity.Properties", "ISetPropertyBag`2"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "Unity.Properties", "ISetPropertyBag`2"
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
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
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
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<
        crate::Unity::Properties::IKeyedProperties_2<
            TSet,
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    > for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(
        &self,
    ) -> &crate::Unity::Properties::IKeyedProperties_2<
        TSet,
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<
        crate::Unity::Properties::IKeyedProperties_2<
            TSet,
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    > for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::IKeyedProperties_2<
        TSet,
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<crate::Unity::Properties::IPropertyBag>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &crate::Unity::Properties::IPropertyBag {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<crate::Unity::Properties::IPropertyBag>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::IPropertyBag {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<crate::Unity::Properties::IPropertyBag_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &crate::Unity::Properties::IPropertyBag_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<crate::Unity::Properties::IPropertyBag_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::IPropertyBag_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsRef<crate::Unity::Properties::ISetPropertyBagAccept_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_ref(&self) -> &crate::Unity::Properties::ISetPropertyBagAccept_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+ISetPropertyBag_2")]
impl<TSet: quest_hook::libil2cpp::Type, TElement: quest_hook::libil2cpp::Type>
    AsMut<crate::Unity::Properties::ISetPropertyBagAccept_1<TSet>>
    for crate::Unity::Properties::ISetPropertyBag_2<TSet, TElement>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Properties::ISetPropertyBagAccept_1<TSet> {
        unsafe { std::mem::transmute(self) }
    }
}
