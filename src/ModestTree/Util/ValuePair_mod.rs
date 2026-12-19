#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ValuePair {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair")]
unsafe impl quest_hook::libil2cpp::Type for crate::ModestTree::Util::ValuePair {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "ModestTree.Util";
    const CLASS_NAME: &'static str = "ValuePair";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("ModestTree.Util", "ValuePair")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "ModestTree.Util", "ValuePair"))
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
#[cfg(feature = "ModestTree+Util+ValuePair")]
impl std::ops::Deref for crate::ModestTree::Util::ValuePair {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "ModestTree+Util+ValuePair")]
impl std::ops::DerefMut for crate::ModestTree::Util::ValuePair {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "ModestTree+Util+ValuePair")]
impl crate::ModestTree::Util::ValuePair {
    pub fn _New_T1_T2_0<T1, T2>(
        first: T1,
        second: T2,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::ModestTree::Util::ValuePair_2<T1, T2>>,
    >
    where
        T1: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T1, T2)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (T1, T2),
                            (T1, T2),
                            quest_hook::libil2cpp::Gc<
                                crate::ModestTree::Util::ValuePair_2<T1, T2>,
                            >,
                            2usize,
                        >("New")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "New",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T1, T2)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "New"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "New"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::ModestTree::Util::ValuePair_2<T1, T2>> =
            unsafe { cordl_method_info.invoke_unchecked((), (first, second))? };
        Ok(__cordl_ret.into())
    }
    pub fn _New_T3_1<T1, T2, T3>(
        first: T1,
        second: T2,
        third: T3,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::ModestTree::Util::ValuePair_3<T1, T2, T3>>,
    >
    where
        T1: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T3: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T1, T2, T3)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (T1, T2, T3),
                            (T1, T2, T3),
                            quest_hook::libil2cpp::Gc<
                                crate::ModestTree::Util::ValuePair_3<T1, T2, T3>,
                            >,
                            3usize,
                        >("New")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "New",
                                3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T1, T2, T3)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "New"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "New"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::ModestTree::Util::ValuePair_3<T1, T2, T3>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (first, second, third))? };
        Ok(__cordl_ret.into())
    }
    pub fn _New_T3_T4_2<T1, T2, T3, T4>(
        first: T1,
        second: T2,
        third: T3,
        fourth: T4,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::ModestTree::Util::ValuePair_4<T1, T2, T3, T4>>,
    >
    where
        T1: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T3: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T4: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T1, T2, T3, T4)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (T1, T2, T3, T4),
                            (T1, T2, T3, T4),
                            quest_hook::libil2cpp::Gc<
                                crate::ModestTree::Util::ValuePair_4<T1, T2, T3, T4>,
                            >,
                            4usize,
                        >("New")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "New",
                                4usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T1, T2, T3, T4)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "New"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "New"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::ModestTree::Util::ValuePair_4<T1, T2, T3, T4>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (first, second, third, fourth))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::ModestTree::Util::ValuePair {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::ModestTree::Util::ValuePair {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
