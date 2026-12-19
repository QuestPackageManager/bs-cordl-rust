#[cfg(feature = "cordl_class_LevelProductDataExtensions")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LevelProductDataExtensions {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_LevelProductDataExtensions")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::LevelProductDataExtensions {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LevelProductDataExtensions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LevelProductDataExtensions")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "LevelProductDataExtensions")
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
#[cfg(feature = "LevelProductDataExtensions")]
impl std::ops::Deref for crate::GlobalNamespace::LevelProductDataExtensions {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LevelProductDataExtensions")]
impl std::ops::DerefMut for crate::GlobalNamespace::LevelProductDataExtensions {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LevelProductDataExtensions")]
impl crate::GlobalNamespace::LevelProductDataExtensions {
    pub fn GetDiscontinuedLevelIds_IEnumerable_1__cordl_bool_Func_2_0<TLevelProductData>(
        levelProductsData: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<TLevelProductData>,
        >,
        isOwnershipDataValid: bool,
        isLevelOwned: quest_hook::libil2cpp::Gc<crate::System::Func_2<TLevelProductData, bool>>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
    >
    where
        TLevelProductData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TLevelProductData))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::IEnumerable_1<
                                    TLevelProductData,
                                >,
                            >,
                            bool,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Func_2<TLevelProductData, bool>,
                            >,
                        ), (TLevelProductData), quest_hook::libil2cpp::Gc<
                            quest_hook::libil2cpp::Il2CppArray<
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            >,
                        >, 3usize>("GetDiscontinuedLevelIds")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetDiscontinuedLevelIds",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TLevelProductData)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "GetDiscontinuedLevelIds"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "GetDiscontinuedLevelIds"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        > = unsafe {
            cordl_method_info
                .invoke_unchecked((), (levelProductsData, isOwnershipDataValid, isLevelOwned))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetDiscontinuedLevelIds_ILevelPackProductData_1_1(
        levelPackProductData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::ILevelPackProductData_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ILevelProductData>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::ILevelPackProductData_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ILevelProductData,
                                >,
                            >,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerable_1<
                                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            >,
                        >, 1usize>("GetDiscontinuedLevelIds")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetDiscontinuedLevelIds",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerable_1<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked((), (levelPackProductData))? };
        Ok(__cordl_ret.into())
    }
    pub fn HasLevelPackEntitlement<TLevelProductData>(
        levelPackProductData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::ILevelPackProductData_1<TLevelProductData>,
        >,
        isLevelOwned: quest_hook::libil2cpp::Gc<crate::System::Func_2<TLevelProductData, bool>>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TLevelProductData: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TLevelProductData))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::ILevelPackProductData_1<TLevelProductData>,
                            >,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Func_2<TLevelProductData, bool>,
                            >,
                        ), (TLevelProductData), bool, 2usize>(
                            "HasLevelPackEntitlement"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HasLevelPackEntitlement",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TLevelProductData)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "HasLevelPackEntitlement"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "HasLevelPackEntitlement"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe {
            cordl_method_info.invoke_unchecked((), (levelPackProductData, isLevelOwned))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IsDiscontinued(
        levelPackProductData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::ILevelPackProductData_1<
                quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ILevelProductData>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::ILevelPackProductData_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::ILevelProductData,
                                >,
                            >,
                        >), (), bool, 1usize>("IsDiscontinued")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsDiscontinued",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (levelPackProductData))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LevelProductDataExtensions")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LevelProductDataExtensions
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LevelProductDataExtensions")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LevelProductDataExtensions
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
