#[cfg(feature = "cordl_class_BGLib+AsyncInitialization+AddressablesLoader")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AddressablesLoader {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BGLib+AsyncInitialization+AddressablesLoader")]
unsafe impl quest_hook::libil2cpp::Type for crate::BGLib::AsyncInitialization::AddressablesLoader {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BGLib.AsyncInitialization";
    const CLASS_NAME: &'static str = "AddressablesLoader";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BGLib.AsyncInitialization",
                "AddressablesLoader",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BGLib.AsyncInitialization", "AddressablesLoader"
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
#[cfg(feature = "BGLib+AsyncInitialization+AddressablesLoader")]
impl std::ops::Deref for crate::BGLib::AsyncInitialization::AddressablesLoader {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BGLib+AsyncInitialization+AddressablesLoader")]
impl std::ops::DerefMut for crate::BGLib::AsyncInitialization::AddressablesLoader {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BGLib+AsyncInitialization+AddressablesLoader")]
impl crate::BGLib::AsyncInitialization::AddressablesLoader {
    pub fn InstantiateFromAddressableToContainer<TInstantiate, TReturn>(
        prefab: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::AddressableAssets::AssetReferenceGameObject,
        >,
        container: quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<TReturn>>,
    >
    where
        TInstantiate: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TReturn: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: quest_hook::libil2cpp::GenericCache<
                    quest_hook::libil2cpp::MethodInfo,
                > = quest_hook::libil2cpp::GenericCache::new();
                METHOD.get::<(Self, (TInstantiate, TReturn))>(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::AddressableAssets::AssetReferenceGameObject,
                                >,
                                quest_hook::libil2cpp::Gc<crate::Zenject::DiContainer>,
                            ), (TInstantiate, TReturn), quest_hook::libil2cpp::Gc<
                                crate::System::Threading::Tasks::Task_1<TReturn>,
                            >, 2usize>(
                                "InstantiateFromAddressableToContainer"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "InstantiateFromAddressableToContainer",
                                    2usize
                                )
                            });
                    __cordl_base_method
                        .make_generic::<(TInstantiate, TReturn)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "InstantiateFromAddressableToContainer"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "InstantiateFromAddressableToContainer"
                            )
                        })
                })
            };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<TReturn>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (prefab, container))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BGLib+AsyncInitialization+AddressablesLoader")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BGLib::AsyncInitialization::AddressablesLoader
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BGLib+AsyncInitialization+AddressablesLoader")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BGLib::AsyncInitialization::AddressablesLoader
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
