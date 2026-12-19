#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactory_2")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct UxmlObjectFactory_2<
    TCreatedType: quest_hook::libil2cpp::Type,
    TTraits: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::UnityEngine::UIElements::BaseUxmlFactory_2<TCreatedType, TTraits>,
    __cordl_phantom_TCreatedType: std::marker::PhantomData<TCreatedType>,
    __cordl_phantom_TTraits: std::marker::PhantomData<TTraits>,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactory_2")]
unsafe impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "UxmlObjectFactory`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.UIElements",
                "UxmlObjectFactory`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.UIElements", "UxmlObjectFactory`2"
                )
            })
            .make_generic::<(TCreatedType, TTraits)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.UIElements", "UxmlObjectFactory`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.UIElements", "UxmlObjectFactory`2"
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
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    std::ops::Deref for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    type Target = crate::UnityEngine::UIElements::BaseUxmlFactory_2<TCreatedType, TTraits>;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    std::ops::DerefMut
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    pub fn CreateObject(
        &mut self,
        bag: quest_hook::libil2cpp::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>,
        cc: crate::UnityEngine::UIElements::CreationContext,
    ) -> quest_hook::libil2cpp::Result<TCreatedType>
    where
        TCreatedType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TTraits: quest_hook::libil2cpp::Type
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
                    13u16, "CreateObject"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: TCreatedType =
            unsafe { cordl_method_info.invoke_unchecked(self, (bag, cc))? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TCreatedType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TTraits: quest_hook::libil2cpp::Type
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
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TCreatedType: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TTraits: quest_hook::libil2cpp::Type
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsRef<crate::UnityEngine::UIElements::IBaseUxmlFactory>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_ref(&self) -> &crate::UnityEngine::UIElements::IBaseUxmlFactory {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsMut<crate::UnityEngine::UIElements::IBaseUxmlFactory>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::UIElements::IBaseUxmlFactory {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsRef<crate::UnityEngine::UIElements::IBaseUxmlObjectFactory>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_ref(&self) -> &crate::UnityEngine::UIElements::IBaseUxmlObjectFactory {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsMut<crate::UnityEngine::UIElements::IBaseUxmlObjectFactory>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_mut(&mut self) -> &mut crate::UnityEngine::UIElements::IBaseUxmlObjectFactory {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsRef<crate::UnityEngine::UIElements::IUxmlObjectFactory_1<TCreatedType>>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_ref(&self) -> &crate::UnityEngine::UIElements::IUxmlObjectFactory_1<TCreatedType> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+UIElements+UxmlObjectFactory_2")]
impl<TCreatedType: quest_hook::libil2cpp::Type, TTraits: quest_hook::libil2cpp::Type>
    AsMut<crate::UnityEngine::UIElements::IUxmlObjectFactory_1<TCreatedType>>
    for crate::UnityEngine::UIElements::UxmlObjectFactory_2<TCreatedType, TTraits>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::UnityEngine::UIElements::IUxmlObjectFactory_1<TCreatedType> {
        unsafe { std::mem::transmute(self) }
    }
}
