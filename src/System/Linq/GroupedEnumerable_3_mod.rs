#[cfg(feature = "cordl_class_System+Linq+GroupedEnumerable_3")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GroupedEnumerable_3<
    TSource: quest_hook::libil2cpp::Type,
    TKey: quest_hook::libil2cpp::Type,
    TElement: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub source:
        quest_hook::libil2cpp::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>,
    pub keySelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TKey>>,
    pub elementSelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TElement>>,
    pub comparer:
        quest_hook::libil2cpp::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
    __cordl_phantom_TSource: std::marker::PhantomData<TSource>,
    __cordl_phantom_TKey: std::marker::PhantomData<TKey>,
    __cordl_phantom_TElement: std::marker::PhantomData<TElement>,
}
#[cfg(feature = "cordl_class_System+Linq+GroupedEnumerable_3")]
unsafe impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > quest_hook::libil2cpp::Type
    for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Linq";
    const CLASS_NAME: &'static str = "GroupedEnumerable`3";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Linq", "GroupedEnumerable`3")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "System.Linq", "GroupedEnumerable`3"
                    )
                })
                .make_generic::<(TSource, TKey, TElement)>()
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to instantiate generic class {}.{}: {e:?}",
                        "System.Linq", "GroupedEnumerable`3"
                    )
                })
                .unwrap_or_else(|| {
                    panic!(
                        "generic class instantiation returned no class for {}.{}",
                        "System.Linq", "GroupedEnumerable`3"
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
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > std::ops::Deref for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > std::ops::DerefMut for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    pub fn GetEnumerator(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerator_1<
                quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
            >,
        >,
    >
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TElement: quest_hook::libil2cpp::Type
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
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerator_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Linq::IGrouping_2<TKey, TElement>,
                                >,
                            >,
                        >, 0usize>("GetEnumerator")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEnumerator",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerator_1<
                quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        source: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<TSource>,
        >,
        keySelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TKey>>,
        elementSelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TElement>>,
        comparer: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEqualityComparer_1<TKey>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TElement: quest_hook::libil2cpp::Type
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
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<TSource>,
                        >,
                        quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TKey>>,
                        quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TElement>>,
                        quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEqualityComparer_1<TKey>,
                        >,
                    ), (), (), 4usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (source, keySelector, elementSelector, comparer),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn System_Collections_IEnumerable_GetEnumerator(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Collections::IEnumerator>,
    >
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TElement: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, ()),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::IEnumerator,
                            >,
                            0usize,
                        >("System.Collections.IEnumerable.GetEnumerator")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "System.Collections.IEnumerable.GetEnumerator", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Collections::IEnumerator> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        source: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<TSource>,
        >,
        keySelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TKey>>,
        elementSelector: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TElement>>,
        comparer: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEqualityComparer_1<TKey>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TKey: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TElement: quest_hook::libil2cpp::Type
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
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::IEnumerable_1<TSource>,
                            >,
                            quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TKey>>,
                            quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TElement>>,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::IEqualityComparer_1<TKey>,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (source, keySelector, elementSelector, comparer))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    >
    AsRef<
        crate::System::Collections::Generic::IEnumerable_1<
            quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
        >,
    > for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_ref(
        &self,
    ) -> &crate::System::Collections::Generic::IEnumerable_1<
        quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    >
    AsMut<
        crate::System::Collections::Generic::IEnumerable_1<
            quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
        >,
    > for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::System::Collections::Generic::IEnumerable_1<
        quest_hook::libil2cpp::Gc<crate::System::Linq::IGrouping_2<TKey, TElement>>,
    > {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > AsRef<crate::System::Collections::IEnumerable>
    for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_ref(&self) -> &crate::System::Collections::IEnumerable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+Linq+GroupedEnumerable_3")]
impl<
        TSource: quest_hook::libil2cpp::Type,
        TKey: quest_hook::libil2cpp::Type,
        TElement: quest_hook::libil2cpp::Type,
    > AsMut<crate::System::Collections::IEnumerable>
    for crate::System::Linq::GroupedEnumerable_3<TSource, TKey, TElement>
{
    fn as_mut(&mut self) -> &mut crate::System::Collections::IEnumerable {
        unsafe { std::mem::transmute(self) }
    }
}
