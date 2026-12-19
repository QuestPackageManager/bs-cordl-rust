#[cfg(feature = "cordl_class_Unity+Properties+KeyValuePairPropertyBag_2")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct KeyValuePairPropertyBag_2<
    TKey: quest_hook::libil2cpp::Type,
    TValue: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::Unity::Properties::PropertyBag_1<
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    >,
    __cordl_phantom_TKey: std::marker::PhantomData<TKey>,
    __cordl_phantom_TValue: std::marker::PhantomData<TValue>,
}
#[cfg(feature = "cordl_class_Unity+Properties+KeyValuePairPropertyBag_2")]
unsafe impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Properties";
    const CLASS_NAME: &'static str = "KeyValuePairPropertyBag`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Unity.Properties",
                "KeyValuePairPropertyBag`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Unity.Properties", "KeyValuePairPropertyBag`2"
                )
            })
            .make_generic::<(TKey, TValue)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "Unity.Properties", "KeyValuePairPropertyBag`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "Unity.Properties", "KeyValuePairPropertyBag`2"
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
#[cfg(feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    type Target = crate::Unity::Properties::PropertyBag_1<
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    >;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    pub fn GetPropertiesEnumerable() -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                quest_hook::libil2cpp::Gc<
                    crate::Unity::Properties::IProperty_1<
                        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
                    >,
                >,
            >,
        >,
    >
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::Unity::Properties::IProperty_1<
                                        crate::System::Collections::Generic::KeyValuePair_2<
                                            TKey,
                                            TValue,
                                        >,
                                    >,
                                >,
                            >,
                        >, 0usize>("GetPropertiesEnumerable")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetPropertiesEnumerable",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                quest_hook::libil2cpp::Gc<
                    crate::Unity::Properties::IProperty_1<
                        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
                    >,
                >,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetProperties_0(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Properties::PropertyCollection_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    >
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 12u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    12u16, "GetProperties"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::Unity::Properties::PropertyCollection_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetProperties_ByRefMut1(
        &mut self,
        container: quest_hook::libil2cpp::ByRefMut<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Properties::PropertyCollection_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    >
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    13u16, "GetProperties"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::Unity::Properties::PropertyCollection_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (container))? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn TryGetProperty(
        &mut self,
        container: quest_hook::libil2cpp::ByRefMut<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
        name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        property: quest_hook::libil2cpp::ByRefMut<
            quest_hook::libil2cpp::Gc<
                crate::Unity::Properties::IProperty_1<
                    crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
                            >,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::ByRefMut<
                                quest_hook::libil2cpp::Gc<
                                    crate::Unity::Properties::IProperty_1<
                                        crate::System::Collections::Generic::KeyValuePair_2<
                                            TKey,
                                            TValue,
                                        >,
                                    >,
                                >,
                            >,
                        ), (), bool, 3usize>("TryGetProperty")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TryGetProperty",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (container, name, property))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    AsRef<
        crate::Unity::Properties::INamedProperties_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    > for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    fn as_ref(
        &self,
    ) -> &crate::Unity::Properties::INamedProperties_1<
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
impl<TKey: quest_hook::libil2cpp::Type, TValue: quest_hook::libil2cpp::Type>
    AsMut<
        crate::Unity::Properties::INamedProperties_1<
            crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
        >,
    > for crate::Unity::Properties::KeyValuePairPropertyBag_2<TKey, TValue>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::Unity::Properties::INamedProperties_1<
        crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
