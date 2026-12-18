#[cfg(feature = "cordl_class_OVRResult")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct OVRResult {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_OVRResult")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::OVRResult {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "OVRResult";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "OVRResult")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "OVRResult"))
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
#[cfg(feature = "OVRResult")]
impl std::ops::Deref for crate::GlobalNamespace::OVRResult {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "OVRResult")]
impl std::ops::DerefMut for crate::GlobalNamespace::OVRResult {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "OVRResult")]
impl crate::GlobalNamespace::OVRResult {
    pub fn From_TResult_TStatus1<TResult, TStatus>(
        result: TResult,
        status: TStatus,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::OVRResult_2<TResult, TStatus>>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TStatus: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TResult, TStatus)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (TResult, TStatus),
                            (TResult, TStatus),
                            crate::GlobalNamespace::OVRResult_2<TResult, TStatus>,
                            2usize,
                        >("From")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "From",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TResult, TStatus)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "From"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "From"
                            )
                        })
                })
        };
        let __cordl_ret: crate::GlobalNamespace::OVRResult_2<TResult, TStatus> =
            unsafe { cordl_method_info.invoke_unchecked((), (result, status))? };
        Ok(__cordl_ret.into())
    }
    pub fn From_TStatus0<TStatus>(
        status: TStatus,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::OVRResult_1<TStatus>>
    where
        TStatus: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TStatus)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (TStatus),
                            (TStatus),
                            crate::GlobalNamespace::OVRResult_1<TStatus>,
                            1usize,
                        >("From")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "From",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TStatus)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "From"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "From"
                            )
                        })
                })
        };
        let __cordl_ret: crate::GlobalNamespace::OVRResult_1<TStatus> =
            unsafe { cordl_method_info.invoke_unchecked((), (status))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_OVRResult")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::OVRResult {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_OVRResult")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::OVRResult {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
