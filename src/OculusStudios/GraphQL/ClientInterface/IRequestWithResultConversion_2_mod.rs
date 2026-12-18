#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IRequestWithResultConversion_2<
    TBackend: quest_hook::libil2cpp::Type,
    TFrontend: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TBackend: std::marker::PhantomData<TBackend>,
    __cordl_phantom_TFrontend: std::marker::PhantomData<TFrontend>,
}
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
unsafe impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "OculusStudios.GraphQL.ClientInterface";
    const CLASS_NAME: &'static str = "IRequestWithResultConversion`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "OculusStudios.GraphQL.ClientInterface",
                "IRequestWithResultConversion`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "OculusStudios.GraphQL.ClientInterface", "IRequestWithResultConversion`2"
                )
            })
            .make_generic::<(TBackend, TFrontend)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "OculusStudios.GraphQL.ClientInterface", "IRequestWithResultConversion`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "OculusStudios.GraphQL.ClientInterface", "IRequestWithResultConversion`2"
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
#[cfg(feature = "OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type>
    std::ops::DerefMut
    for crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type>
    crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    pub fn ConvertResponseModel(
        &mut self,
        backendModel: TBackend,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<TFrontend>>,
    >
    where
        TBackend: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TFrontend: quest_hook::libil2cpp::Type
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
                    0u16, "ConvertResponseModel"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<TFrontend>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (backendModel))? };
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
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IRequestWithResultConversion_2")]
impl<TBackend: quest_hook::libil2cpp::Type, TFrontend: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::OculusStudios::GraphQL::ClientInterface::IRequestWithResultConversion_2<
        TBackend,
        TFrontend,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
