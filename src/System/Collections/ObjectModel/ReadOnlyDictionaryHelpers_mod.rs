#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ReadOnlyDictionaryHelpers {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Collections.ObjectModel";
    const CLASS_NAME: &'static str = "ReadOnlyDictionaryHelpers";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Collections.ObjectModel",
                "ReadOnlyDictionaryHelpers",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Collections.ObjectModel", "ReadOnlyDictionaryHelpers"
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
#[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
impl std::ops::Deref for crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
impl std::ops::DerefMut for crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
impl crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers {
    pub fn CopyToNonGenericICollectionHelper<T>(
        collection: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::ICollection_1<T>,
        >,
        array: quest_hook::libil2cpp::Gc<crate::System::Array>,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::ICollection_1<T>,
                            >,
                            quest_hook::libil2cpp::Gc<crate::System::Array>,
                            i32,
                        ), (T), quest_hook::libil2cpp::Void, 3usize>(
                            "CopyToNonGenericICollectionHelper",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyToNonGenericICollectionHelper",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CopyToNonGenericICollectionHelper"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CopyToNonGenericICollectionHelper"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (collection, array, index))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Collections::ObjectModel::ReadOnlyDictionaryHelpers
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
