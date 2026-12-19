#[cfg(feature = "cordl_class_Unity+Collections+FixedStringMethods")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FixedStringMethods {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedStringMethods")]
unsafe impl quest_hook::libil2cpp::Type for crate::Unity::Collections::FixedStringMethods {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Collections";
    const CLASS_NAME: &'static str = "FixedStringMethods";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Unity.Collections", "FixedStringMethods")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Unity.Collections", "FixedStringMethods"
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
#[cfg(feature = "Unity+Collections+FixedStringMethods")]
impl std::ops::Deref for crate::Unity::Collections::FixedStringMethods {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Collections+FixedStringMethods")]
impl std::ops::DerefMut for crate::Unity::Collections::FixedStringMethods {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Collections+FixedStringMethods")]
impl crate::Unity::Collections::FixedStringMethods {
    pub fn AppendFormat_ByRef1<T, U, T0, T1>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T1: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, U, T0, T1))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                            quest_hook::libil2cpp::ByRef<T0>,
                            quest_hook::libil2cpp::ByRef<T1>,
                        ), (T, U, T0, T1), crate::Unity::Collections::FormatError, 4usize>(
                            "AppendFormat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AppendFormat",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U, T0, T1)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "AppendFormat"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "AppendFormat"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (dest, format, arg0, arg1))? };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRefMut_ByRef_ByRef0<T, U, T0>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, U, T0))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                            quest_hook::libil2cpp::ByRef<T0>,
                        ), (T, U, T0), crate::Unity::Collections::FormatError, 3usize>(
                            "AppendFormat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AppendFormat",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U, T0)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "AppendFormat"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "AppendFormat"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (dest, format, arg0))? };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef2<T, U, T0, T1, T2>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
            METHOD.get::<(Self, (T, U, T0, T1, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                            quest_hook::libil2cpp::ByRef<T0>,
                            quest_hook::libil2cpp::ByRef<T1>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, U, T0, T1, T2), crate::Unity::Collections::FormatError, 5usize>(
                            "AppendFormat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AppendFormat",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U, T0, T1, T2)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "AppendFormat"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "AppendFormat"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (dest, format, arg0, arg1, arg2))? };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef3<T, U, T0, T1, T2, T3>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
            METHOD.get::<(Self, (T, U, T0, T1, T2, T3))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                            quest_hook::libil2cpp::ByRef<T0>,
                            quest_hook::libil2cpp::ByRef<T1>,
                            quest_hook::libil2cpp::ByRef<T2>,
                            quest_hook::libil2cpp::ByRef<T3>,
                        ), (T, U, T0, T1, T2, T3), crate::Unity::Collections::FormatError, 6usize>(
                            "AppendFormat",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AppendFormat",
                                6usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U, T0, T1, T2, T3)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "AppendFormat"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "AppendFormat"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked((), (dest, format, arg0, arg1, arg2, arg3))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef4<T, U, T0, T1, T2, T3, T4>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
                    (Self, (T, U, T0, T1, T2, T3, T4)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                            ),
                            (T, U, T0, T1, T2, T3, T4),
                            crate::Unity::Collections::FormatError,
                            7usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 7usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked((), (dest, format, arg0, arg1, arg2, arg3, arg4))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef_ByRef5<T, U, T0, T1, T2, T3, T4, T5>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
        arg5: quest_hook::libil2cpp::ByRef<T5>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
        T5: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T, U, T0, T1, T2, T3, T4, T5)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                                quest_hook::libil2cpp::ByRef<T5>,
                            ),
                            (T, U, T0, T1, T2, T3, T4, T5),
                            crate::Unity::Collections::FormatError,
                            8usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 8usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4, T5)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info
                .invoke_unchecked((), (dest, format, arg0, arg1, arg2, arg3, arg4, arg5))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef6<T, U, T0, T1, T2, T3, T4, T5, T6>(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
        arg5: quest_hook::libil2cpp::ByRef<T5>,
        arg6: quest_hook::libil2cpp::ByRef<T6>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
        T5: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T6: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T, U, T0, T1, T2, T3, T4, T5, T6)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                                quest_hook::libil2cpp::ByRef<T5>,
                                quest_hook::libil2cpp::ByRef<T6>,
                            ),
                            (T, U, T0, T1, T2, T3, T4, T5, T6),
                            crate::Unity::Collections::FormatError,
                            9usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 9usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4, T5, T6)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info
                .invoke_unchecked((), (dest, format, arg0, arg1, arg2, arg3, arg4, arg5, arg6))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef7<
        T,
        U,
        T0,
        T1,
        T2,
        T3,
        T4,
        T5,
        T6,
        T7,
    >(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
        arg5: quest_hook::libil2cpp::ByRef<T5>,
        arg6: quest_hook::libil2cpp::ByRef<T6>,
        arg7: quest_hook::libil2cpp::ByRef<T7>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
        T5: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T6: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T7: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T, U, T0, T1, T2, T3, T4, T5, T6, T7)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                                quest_hook::libil2cpp::ByRef<T5>,
                                quest_hook::libil2cpp::ByRef<T6>,
                                quest_hook::libil2cpp::ByRef<T7>,
                            ),
                            (T, U, T0, T1, T2, T3, T4, T5, T6, T7),
                            crate::Unity::Collections::FormatError,
                            10usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 10usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4, T5, T6, T7)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (dest, format, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef8<
        T,
        U,
        T0,
        T1,
        T2,
        T3,
        T4,
        T5,
        T6,
        T7,
        T8,
    >(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
        arg5: quest_hook::libil2cpp::ByRef<T5>,
        arg6: quest_hook::libil2cpp::ByRef<T6>,
        arg7: quest_hook::libil2cpp::ByRef<T7>,
        arg8: quest_hook::libil2cpp::ByRef<T8>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
        T5: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T6: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T7: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T8: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                                quest_hook::libil2cpp::ByRef<T5>,
                                quest_hook::libil2cpp::ByRef<T6>,
                                quest_hook::libil2cpp::ByRef<T7>,
                                quest_hook::libil2cpp::ByRef<T8>,
                            ),
                            (T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8),
                            crate::Unity::Collections::FormatError,
                            11usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 11usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    dest, format, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendFormat_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef_ByRef9<
        T,
        U,
        T0,
        T1,
        T2,
        T3,
        T4,
        T5,
        T6,
        T7,
        T8,
        T9,
    >(
        dest: quest_hook::libil2cpp::ByRefMut<T>,
        format: quest_hook::libil2cpp::ByRef<U>,
        arg0: quest_hook::libil2cpp::ByRef<T0>,
        arg1: quest_hook::libil2cpp::ByRef<T1>,
        arg2: quest_hook::libil2cpp::ByRef<T2>,
        arg3: quest_hook::libil2cpp::ByRef<T3>,
        arg4: quest_hook::libil2cpp::ByRef<T4>,
        arg5: quest_hook::libil2cpp::ByRef<T5>,
        arg6: quest_hook::libil2cpp::ByRef<T6>,
        arg7: quest_hook::libil2cpp::ByRef<T7>,
        arg8: quest_hook::libil2cpp::ByRef<T8>,
        arg9: quest_hook::libil2cpp::ByRef<T9>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T0: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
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
        T5: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T6: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T7: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T8: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T9: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8, T9)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<T>,
                                quest_hook::libil2cpp::ByRef<U>,
                                quest_hook::libil2cpp::ByRef<T0>,
                                quest_hook::libil2cpp::ByRef<T1>,
                                quest_hook::libil2cpp::ByRef<T2>,
                                quest_hook::libil2cpp::ByRef<T3>,
                                quest_hook::libil2cpp::ByRef<T4>,
                                quest_hook::libil2cpp::ByRef<T5>,
                                quest_hook::libil2cpp::ByRef<T6>,
                                quest_hook::libil2cpp::ByRef<T7>,
                                quest_hook::libil2cpp::ByRef<T8>,
                                quest_hook::libil2cpp::ByRef<T9>,
                            ),
                            (T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8, T9),
                            crate::Unity::Collections::FormatError,
                            12usize,
                        >("AppendFormat")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendFormat", 12usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U, T0, T1, T2, T3, T4, T5, T6, T7, T8, T9)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendFormat"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendFormat"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    dest, format, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AppendRawByte<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        a: u8,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, u8),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("AppendRawByte")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AppendRawByte", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "AppendRawByte"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AppendRawByte"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, a))? };
        Ok(__cordl_ret.into())
    }
    pub fn AppendScientific<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        source: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        sourceLength: i32,
        decimalExponent: i32,
        decimalSeparator: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            char,
                        ), (T), crate::Unity::Collections::FormatError, 5usize>(
                            "AppendScientific"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AppendScientific",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "AppendScientific"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "AppendScientific"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (fs, source, sourceLength, decimalExponent, decimalSeparator),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Append_ByRef8<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), crate::Unity::Collections::FormatError, 2usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_Il2CppObject_i32_9<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        utf8Bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        utf8BytesLength: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), crate::Unity::Collections::FormatError, 3usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, utf8Bytes, utf8BytesLength))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_Il2CppString10<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        s: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (T), crate::Unity::Collections::FormatError, 2usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, s))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_Unicode_Rune0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), crate::Unity::Collections::FormatError, 2usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, rune))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_Unicode_Rune_i32_2<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
        count: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                            i32,
                        ), (T), crate::Unity::Collections::FormatError, 3usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, rune, count))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append__cordl_char1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        ch: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, char),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, ch))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append__cordl_char__cordl_char11<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        a: char,
        b: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, char, char),
                            (T),
                            crate::Unity::Collections::FormatError,
                            3usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, a, b))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append__cordl_char__cordl_char__cordl_char12<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        a: char,
        b: char,
        c: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, char, char, char),
                            (T),
                            crate::Unity::Collections::FormatError,
                            4usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                4usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, a, b, c))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append__cordl_char__cordl_char__cordl_char__cordl_char__cordl_char__cordl_char__cordl_char__cordl_char13<
        T,
    >(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        a: char,
        b: char,
        c: char,
        d: char,
        e: char,
        f: char,
        g: char,
        h: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                        ), (T), crate::Unity::Collections::FormatError, 9usize>(
                            "Append"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Append",
                                9usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Append")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Append"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, a, b, c, d, e, f, g, h))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_f32__cordl_char7<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: f32,
        decimalSeparator: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, f32, char),
                            (T),
                            crate::Unity::Collections::FormatError,
                            3usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input, decimalSeparator))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_i32_4<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, i32),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_i64_3<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: i64,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, i64),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_u32_6<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: u32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, u32),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn Append_u64_5<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: u64,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, u64),
                            (T),
                            crate::Unity::Collections::FormatError,
                            2usize,
                        >("Append")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Append",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Append"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Append"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn CheckSubstringInRange(
        strLength: i32,
        startIndex: i32,
        length: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (i32, i32, i32),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("CheckSubstringInRange")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CheckSubstringInRange", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (strLength, startIndex, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn CompareTo_ByRef1<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), i32, 2usize>("CompareTo")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CompareTo",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CompareTo"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CompareTo"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn CompareTo_Il2CppObject_i32_0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), i32, 3usize>("CompareTo")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CompareTo",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CompareTo"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CompareTo"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen))? };
        Ok(__cordl_ret.into())
    }
    pub fn ComputeHashCode<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>),
                            (T),
                            i32,
                            1usize,
                        >("ComputeHashCode")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ComputeHashCode", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "ComputeHashCode"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "ComputeHashCode"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn Contains<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), bool, 2usize>("Contains")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Contains",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Contains")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Contains"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertToString<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>),
                            (T),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >,
                            1usize,
                        >("ConvertToString")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertToString", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "ConvertToString"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "ConvertToString"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn CopyFromTruncated_ByRef1<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::CopyError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), crate::Unity::Collections::CopyError, 2usize>(
                            "CopyFromTruncated",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyFromTruncated",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CopyFromTruncated"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CopyFromTruncated"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::CopyError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn CopyFromTruncated_Il2CppString0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        s: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::CopyError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (T), crate::Unity::Collections::CopyError, 2usize>(
                            "CopyFromTruncated"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyFromTruncated",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CopyFromTruncated"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CopyFromTruncated"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::CopyError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, s))? };
        Ok(__cordl_ret.into())
    }
    pub fn CopyFrom_ByRef0<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        input: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::CopyError>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), crate::Unity::Collections::CopyError, 2usize>(
                            "CopyFrom"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyFrom",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "CopyFrom")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CopyFrom"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::CopyError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, input))? };
        Ok(__cordl_ret.into())
    }
    pub fn CopyFrom_Il2CppString1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        s: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::CopyError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (T), crate::Unity::Collections::CopyError, 2usize>(
                            "CopyFrom"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CopyFrom",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "CopyFrom")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CopyFrom"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::CopyError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, s))? };
        Ok(__cordl_ret.into())
    }
    pub fn EffectiveSizeOf<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>),
                            (T),
                            i32,
                            1usize,
                        >("EffectiveSizeOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "EffectiveSizeOf", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "EffectiveSizeOf"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "EffectiveSizeOf"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn EndsWith_ByRef1<T, U>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<U>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, U))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                        ), (T, U), bool, 2usize>("EndsWith")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EndsWith",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "EndsWith")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "EndsWith"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn EndsWith_Unicode_Rune0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), bool, 2usize>("EndsWith")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EndsWith",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "EndsWith")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "EndsWith"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, rune))? };
        Ok(__cordl_ret.into())
    }
    pub fn Equals_ByRef1<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), bool, 2usize>("Equals")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Equals",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Equals")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Equals"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn Equals_Il2CppObject_i32_0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), bool, 3usize>("Equals")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Equals",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Equals")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Equals"
                        )
                    })
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen))? };
        Ok(__cordl_ret.into())
    }
    pub fn Found_ByRefMut_ByRefMut__cordl_char__cordl_char__cordl_char0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        a: char,
        b: char,
        c: char,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            char,
                            char,
                            char,
                        ), (T), bool, 5usize>("Found")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Found",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Found")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Found"
                        )
                    })
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, offset, a, b, c))? };
        Ok(__cordl_ret.into())
    }
    pub fn Found__cordl_char__cordl_char__cordl_char__cordl_char__cordl_char1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        a: char,
        b: char,
        c: char,
        d: char,
        e: char,
        f: char,
        g: char,
        h: char,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                            char,
                        ), (T), bool, 10usize>("Found")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Found",
                                10usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Found")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Found"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe {
            cordl_method_info.invoke_unchecked((), (fs, offset, a, b, c, d, e, f, g, h))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IndexOf_ByRef3<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), i32, 2usize>("IndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IndexOf",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "IndexOf")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn IndexOf_ByRef_i32_i32_4<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
        startIndex: i32,
        distance: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                            i32,
                            i32,
                        ), (T, T2), i32, 4usize>("IndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IndexOf",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "IndexOf")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, other, startIndex, distance))? };
        Ok(__cordl_ret.into())
    }
    pub fn IndexOf_Il2CppObject_i32_1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), i32, 3usize>("IndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IndexOf",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "IndexOf")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen))? };
        Ok(__cordl_ret.into())
    }
    pub fn IndexOf_Il2CppObject_i32_i32_i32_2<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
        startIndex: i32,
        distance: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            i32,
                        ), (T), i32, 5usize>("IndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IndexOf",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "IndexOf")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen, startIndex, distance))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn IndexOf_Unicode_Rune0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), i32, 2usize>("IndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IndexOf",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "IndexOf")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, rune))? };
        Ok(__cordl_ret.into())
    }
    pub fn LastIndexOf_ByRef3<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                        ), (T, T2), i32, 2usize>("LastIndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LastIndexOf",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "LastIndexOf"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "LastIndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn LastIndexOf_ByRef_i32_i32_4<T, T2>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<T2>,
        startIndex: i32,
        distance: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        T2: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, T2))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<T2>,
                            i32,
                            i32,
                        ), (T, T2), i32, 4usize>("LastIndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LastIndexOf",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, T2)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "LastIndexOf"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "LastIndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, other, startIndex, distance))? };
        Ok(__cordl_ret.into())
    }
    pub fn LastIndexOf_Il2CppObject_i32_1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), i32, 3usize>("LastIndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LastIndexOf",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "LastIndexOf"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "LastIndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen))? };
        Ok(__cordl_ret.into())
    }
    pub fn LastIndexOf_Il2CppObject_i32_i32_i32_2<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        bytesLen: i32,
        startIndex: i32,
        distance: i32,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            i32,
                        ), (T), i32, 5usize>("LastIndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LastIndexOf",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "LastIndexOf"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "LastIndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked((), (fs, bytes, bytesLen, startIndex, distance))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn LastIndexOf_Unicode_Rune0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), i32, 2usize>("LastIndexOf")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "LastIndexOf",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "LastIndexOf"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "LastIndexOf"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, rune))? };
        Ok(__cordl_ret.into())
    }
    pub fn ParseLongInternal<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        value: quest_hook::libil2cpp::ByRefMut<i64>,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            quest_hook::libil2cpp::ByRefMut<i64>,
                        ), (T), bool, 3usize>("ParseLongInternal")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ParseLongInternal",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ParseLongInternal"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ParseLongInternal"
                        )
                    })
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, offset, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn Parse_ByRefMut_ByRefMut_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        output: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::ParseError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (T), crate::Unity::Collections::ParseError, 3usize>(
                            "Parse"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Parse",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Parse")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Parse"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::ParseError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, offset, output))? };
        Ok(__cordl_ret.into())
    }
    pub fn Parse_ByRefMut_ByRefMut_ByRefMut1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        output: quest_hook::libil2cpp::ByRefMut<u32>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::ParseError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            quest_hook::libil2cpp::ByRefMut<u32>,
                        ), (T), crate::Unity::Collections::ParseError, 3usize>(
                            "Parse"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Parse",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Parse")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Parse"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::ParseError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, offset, output))? };
        Ok(__cordl_ret.into())
    }
    pub fn Parse__cordl_char2<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        offset: quest_hook::libil2cpp::ByRefMut<i32>,
        output: quest_hook::libil2cpp::ByRefMut<f32>,
        decimalSeparator: char,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::ParseError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            quest_hook::libil2cpp::ByRefMut<f32>,
                            char,
                        ), (T), crate::Unity::Collections::ParseError, 4usize>(
                            "Parse"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Parse",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Parse")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Parse"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::ParseError = unsafe {
            cordl_method_info.invoke_unchecked((), (fs, offset, output, decimalSeparator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Peek<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::Unicode_Rune>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, i32),
                            (T),
                            crate::Unity::Collections::Unicode_Rune,
                            2usize,
                        >("Peek")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Peek",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Peek"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Peek"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::Unicode_Rune =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, index))? };
        Ok(__cordl_ret.into())
    }
    pub fn Read<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        index: quest_hook::libil2cpp::ByRefMut<i32>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::Unicode_Rune>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                        ), (T), crate::Unity::Collections::Unicode_Rune, 2usize>(
                            "Read"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Read",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Read")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Read"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::Unicode_Rune =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, index))? };
        Ok(__cordl_ret.into())
    }
    pub fn StartsWith_ByRef1<T, U>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        other: quest_hook::libil2cpp::ByRef<U>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        U: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T, U))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRef<U>,
                        ), (T, U), bool, 2usize>("StartsWith")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "StartsWith",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "StartsWith"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "StartsWith"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, other))? };
        Ok(__cordl_ret.into())
    }
    pub fn StartsWith_Unicode_Rune0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<bool>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), bool, 2usize>("StartsWith")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "StartsWith",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "StartsWith"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "StartsWith"
                        )
                    })
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (fs, rune))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_AllocatorManager_AllocatorHandle3(
        str: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        startIndex: i32,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            i32,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 3usize>(
                            "Substring"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Substring",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (str, startIndex, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_ByRefMut_i32_1<T>(
        str: quest_hook::libil2cpp::ByRefMut<T>,
        startIndex: i32,
    ) -> quest_hook::libil2cpp::Result<T>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, i32),
                            (T),
                            T,
                            2usize,
                        >("Substring")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Substring", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "Substring"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Substring"
                            )
                        })
                })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (str, startIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_ByRefMut_i32_5(
        str: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        startIndex: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            i32,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "Substring"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Substring",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (str, startIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_i32_0<T>(
        str: quest_hook::libil2cpp::ByRefMut<T>,
        startIndex: i32,
        length: i32,
    ) -> quest_hook::libil2cpp::Result<T>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>, i32, i32),
                            (T),
                            T,
                            3usize,
                        >("Substring")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Substring", 3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "Substring"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Substring"
                            )
                        })
                })
        };
        let __cordl_ret: T =
            unsafe { cordl_method_info.invoke_unchecked((), (str, startIndex, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_i32_4(
        str: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        startIndex: i32,
        length: i32,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            i32,
                            i32,
                        ), (), crate::Unity::Collections::NativeText, 3usize>(
                            "Substring"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Substring",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (str, startIndex, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn Substring_i32_AllocatorManager_AllocatorHandle2(
        str: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        startIndex: i32,
        length: i32,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            i32,
                            i32,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 4usize>(
                            "Substring"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Substring",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText = unsafe {
            cordl_method_info.invoke_unchecked((), (str, startIndex, length, allocator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ToLowerAscii_AllocatorManager_AllocatorHandle1(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 2usize>(
                            "ToLowerAscii",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToLowerAscii",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToLowerAscii_AllocatorManager_AllocatorHandle2(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "ToLowerAscii"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToLowerAscii",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToLowerAscii_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<T>), (T), T, 1usize>(
                            "ToLowerAscii",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToLowerAscii",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ToLowerAscii"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ToLowerAscii"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToUpperAscii_AllocatorManager_AllocatorHandle1(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 2usize>(
                            "ToUpperAscii",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToUpperAscii",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToUpperAscii_AllocatorManager_AllocatorHandle2(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "ToUpperAscii"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToUpperAscii",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToUpperAscii_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<T>), (T), T, 1usize>(
                            "ToUpperAscii",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToUpperAscii",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ToUpperAscii"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ToUpperAscii"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEndIndex_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>),
                            (T),
                            i32,
                            1usize,
                        >("TrimEndIndex")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "TrimEndIndex", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "TrimEndIndex"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "TrimEndIndex"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEndIndex_ReadOnlySpan_1_1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (T), i32, 2usize>("TrimEndIndex")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEndIndex",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "TrimEndIndex"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimEndIndex"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_AllocatorManager_AllocatorHandle1(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 2usize>(
                            "TrimEnd",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_AllocatorManager_AllocatorHandle2(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "TrimEnd"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_4(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 3usize>(
                            "TrimEnd",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_5(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::NativeText, 3usize>(
                            "TrimEnd"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<T>), (T), T, 1usize>(
                            "TrimEnd",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "TrimEnd")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimEnd"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimEnd_ReadOnlySpan_1_3<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (T), T, 2usize>("TrimEnd")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimEnd",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "TrimEnd")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimEnd"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStartIndex_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRefMut<T>),
                            (T),
                            i32,
                            1usize,
                        >("TrimStartIndex")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "TrimStartIndex", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "TrimStartIndex"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "TrimStartIndex"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStartIndex_ReadOnlySpan_1_1<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (T), i32, 2usize>("TrimStartIndex")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStartIndex",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "TrimStartIndex"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimStartIndex"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (fs, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_AllocatorManager_AllocatorHandle1(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 2usize>(
                            "TrimStart",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_AllocatorManager_AllocatorHandle2(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "TrimStart"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_4(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 3usize>(
                            "TrimStart",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_5(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::NativeText, 3usize>(
                            "TrimStart"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<T>), (T), T, 1usize>(
                            "TrimStart",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "TrimStart"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimStart"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn TrimStart_ReadOnlySpan_1_3<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (T), T, 2usize>("TrimStart")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TrimStart",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "TrimStart"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TrimStart"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_AllocatorManager_AllocatorHandle1(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 2usize>(
                            "Trim",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_AllocatorManager_AllocatorHandle2(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                        ), (), crate::Unity::Collections::NativeText, 2usize>(
                            "Trim"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_4(
        fs: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
        >,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Collections::LowLevel::Unsafe::UnsafeText,
                            >,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::LowLevel::Unsafe::UnsafeText, 3usize>(
                            "Trim",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_AllocatorManager_AllocatorHandle_ReadOnlySpan_1_5(
        fs: quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
        allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeText> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<crate::Unity::Collections::NativeText>,
                            crate::Unity::Collections::AllocatorManager_AllocatorHandle,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (), crate::Unity::Collections::NativeText, 3usize>(
                            "Trim"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::Unity::Collections::NativeText =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, allocator, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_ByRefMut0<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<T>), (T), T, 1usize>(
                            "Trim",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Trim")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Trim"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs))? };
        Ok(__cordl_ret.into())
    }
    pub fn Trim_ReadOnlySpan_1_3<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        trimRunes: crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
    ) -> quest_hook::libil2cpp::Result<T>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::ReadOnlySpan_1<crate::Unity::Collections::Unicode_Rune>,
                        ), (T), T, 2usize>("Trim")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Trim",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Trim")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Trim"
                        )
                    })
            })
        };
        let __cordl_ret: T = unsafe { cordl_method_info.invoke_unchecked((), (fs, trimRunes))? };
        Ok(__cordl_ret.into())
    }
    pub fn Write<T>(
        fs: quest_hook::libil2cpp::ByRefMut<T>,
        index: quest_hook::libil2cpp::ByRefMut<i32>,
        rune: crate::Unity::Collections::Unicode_Rune,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::FormatError>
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
                            quest_hook::libil2cpp::ByRefMut<T>,
                            quest_hook::libil2cpp::ByRefMut<i32>,
                            crate::Unity::Collections::Unicode_Rune,
                        ), (T), crate::Unity::Collections::FormatError, 3usize>(
                            "Write"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Write",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Write")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Write"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::FormatError =
            unsafe { cordl_method_info.invoke_unchecked((), (fs, index, rune))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedStringMethods")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Collections::FixedStringMethods {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedStringMethods")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Collections::FixedStringMethods {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
