#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct NativeSortExtension {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension")]
unsafe impl quest_hook::libil2cpp::Type for crate::Unity::Collections::NativeSortExtension {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Collections";
    const CLASS_NAME: &'static str = "NativeSortExtension";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Unity.Collections", "NativeSortExtension")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Unity.Collections", "NativeSortExtension"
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
#[cfg(feature = "Unity+Collections+NativeSortExtension")]
impl std::ops::Deref for crate::Unity::Collections::NativeSortExtension {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Collections+NativeSortExtension")]
impl std::ops::DerefMut for crate::Unity::Collections::NativeSortExtension {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Collections+NativeSortExtension")]
impl crate::Unity::Collections::NativeSortExtension {
    pub const k_IntrosortSizeThreshold: i32 = 16i32;
    #[cfg(feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
    pub type DefaultComparer_1<T: quest_hook::libil2cpp::Type> =
        crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>;
    pub fn BinarySearch_Il2CppObject_i32_T0<T>(
        ptr: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        value: T,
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            T,
                        ), (T), i32, 3usize>("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinarySearch",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "BinarySearch"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "BinarySearch"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (ptr, length, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_Il2CppObject_i32_T_U1<T, U>(
        ptr: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            T,
                            U,
                        ), (T, U), i32, 4usize>("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinarySearch",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "BinarySearch"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "BinarySearch"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (ptr, length, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeArray_1_ReadOnly_T4<T>(
        array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>,
        value: T,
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
                            (crate::Unity::Collections::NativeArray_1_ReadOnly<T>, T),
                            (T),
                            i32,
                            2usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (array, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeArray_1_ReadOnly_T_U5<T, U>(
        array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeArray_1_ReadOnly<T>, T, U),
                            (T, U),
                            i32,
                            3usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (array, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeArray_1_T2<T>(
        array: crate::Unity::Collections::NativeArray_1<T>,
        value: T,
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
                            (crate::Unity::Collections::NativeArray_1<T>, T),
                            (T),
                            i32,
                            2usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (array, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeArray_1_T_U3<T, U>(
        array: crate::Unity::Collections::NativeArray_1<T>,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeArray_1<T>, T, U),
                            (T, U),
                            i32,
                            3usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (array, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeList_1_T6<T>(
        list: crate::Unity::Collections::NativeList_1<T>,
        value: T,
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
                            (crate::Unity::Collections::NativeList_1<T>, T),
                            (T),
                            i32,
                            2usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (list, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeList_1_T_U7<T, U>(
        list: crate::Unity::Collections::NativeList_1<T>,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeList_1<T>, T, U),
                            (T, U),
                            i32,
                            3usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (list, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeSlice_1_T10<T>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
        value: T,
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
                            (crate::Unity::Collections::NativeSlice_1<T>, T),
                            (T),
                            i32,
                            2usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (slice, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_NativeSlice_1_T_U11<T, U>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeSlice_1<T>, T, U),
                            (T, U),
                            i32,
                            3usize,
                        >("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BinarySearch", 3usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "BinarySearch"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "BinarySearch"
                            )
                        })
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (slice, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_UnsafeList_1_T8<T>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
        value: T,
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
                            crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
                            T,
                        ), (T), i32, 2usize>("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinarySearch",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "BinarySearch"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "BinarySearch"
                        )
                    })
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (list, value))? };
        Ok(__cordl_ret.into())
    }
    pub fn BinarySearch_UnsafeList_1_T_U9<T, U>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
        value: T,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
                            T,
                            U,
                        ), (T, U), i32, 3usize>("BinarySearch")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BinarySearch",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "BinarySearch"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "BinarySearch"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (list, value, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn CheckComparer<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 3usize>(
                            "CheckComparer"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CheckComparer",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CheckComparer"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CheckComparer"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn CheckStrideMatchesSize<T>(
        stride: i32,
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
                        .find_static_method::<(i32), (T), quest_hook::libil2cpp::Void, 1usize>(
                            "CheckStrideMatchesSize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CheckStrideMatchesSize",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "CheckStrideMatchesSize"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CheckStrideMatchesSize"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (stride))? };
        Ok(__cordl_ret.into())
    }
    pub fn HeapSort<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: i32,
        hi: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "HeapSort"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HeapSort",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "HeapSort")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "HeapSort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn HeapSortStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: quest_hook::libil2cpp::ByRef<i32>,
        hi: quest_hook::libil2cpp::ByRef<i32>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "HeapSortStruct"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HeapSortStruct",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "HeapSortStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "HeapSortStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Heapify<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        i: i32,
        n: i32,
        lo: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 5usize>(
                            "Heapify"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Heapify",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Heapify")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Heapify"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, i, n, lo, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn HeapifyStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        i: i32,
        n: i32,
        lo: quest_hook::libil2cpp::ByRef<i32>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            quest_hook::libil2cpp::ByRef<i32>,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 5usize>(
                            "HeapifyStruct"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HeapifyStruct",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "HeapifyStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "HeapifyStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, i, n, lo, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn InsertionSort<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: i32,
        hi: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "InsertionSort"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InsertionSort",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "InsertionSort"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "InsertionSort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn InsertionSortStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: quest_hook::libil2cpp::ByRef<i32>,
        hi: quest_hook::libil2cpp::ByRef<i32>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "InsertionSortStruct"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InsertionSortStruct",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "InsertionSortStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "InsertionSortStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn IntroSort<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 3usize>(
                            "IntroSort"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IntroSort",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "IntroSort"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IntroSort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn IntroSortStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 3usize>(
                            "IntroSortStruct"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IntroSortStruct",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "IntroSortStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IntroSortStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn IntroSortStruct_R<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: quest_hook::libil2cpp::ByRef<i32>,
        _hi: quest_hook::libil2cpp::ByRef<i32>,
        depth: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 5usize>(
                            "IntroSortStruct_R"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IntroSortStruct_R",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "IntroSortStruct_R"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IntroSortStruct_R"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, _hi, depth, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn IntroSort_R<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: i32,
        hi: i32,
        depth: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 5usize>(
                            "IntroSort_R"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IntroSort_R",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "IntroSort_R"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "IntroSort_R"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, depth, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Partition<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: i32,
        hi: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            U,
                        ), (T, U), i32, 4usize>("Partition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Partition",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "Partition"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Partition"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn PartitionStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lo: quest_hook::libil2cpp::ByRef<i32>,
        hi: quest_hook::libil2cpp::ByRef<i32>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<i32>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            quest_hook::libil2cpp::ByRef<i32>,
                            U,
                        ), (T, U), i32, 4usize>("PartitionStruct")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PartitionStruct",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "PartitionStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "PartitionStruct"
                        )
                    })
            })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lo, hi, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJobDefer_NativeList_1_0<T>(
        list: crate::Unity::Collections::NativeList_1<T>,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJobDefer_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            (crate::Unity::Collections::NativeList_1<T>),
                            (T),
                            crate::Unity::Collections::SortJobDefer_2<
                                T,
                                crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<
                                    T,
                                >,
                            >,
                            1usize,
                        >("SortJobDefer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJobDefer", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "SortJobDefer"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJobDefer"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJobDefer_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (list))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJobDefer_U1<T, U>(
        list: crate::Unity::Collections::NativeList_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJobDefer_2<T, U>>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeList_1<T>, U),
                            (T, U),
                            crate::Unity::Collections::SortJobDefer_2<T, U>,
                            2usize,
                        >("SortJobDefer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJobDefer", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "SortJobDefer"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJobDefer"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJobDefer_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (list, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_Il2CppObject_i32_0<T>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), crate::Unity::Collections::SortJob_2<
                            T,
                            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
                        >, 2usize>("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SortJob",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "SortJob")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SortJob"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (array, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_Il2CppObject_i32_U1<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJob_2<T, U>>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            U,
                        ), (T, U), crate::Unity::Collections::SortJob_2<T, U>, 3usize>(
                            "SortJob"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SortJob",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "SortJob")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SortJob"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeArray_1_2<T>(
        array: crate::Unity::Collections::NativeArray_1<T>,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            (crate::Unity::Collections::NativeArray_1<T>),
                            (T),
                            crate::Unity::Collections::SortJob_2<
                                T,
                                crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<
                                    T,
                                >,
                            >,
                            1usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (array))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeArray_1_U3<T, U>(
        array: crate::Unity::Collections::NativeArray_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJob_2<T, U>>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeArray_1<T>, U),
                            (T, U),
                            crate::Unity::Collections::SortJob_2<T, U>,
                            2usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (array, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeList_1_4<T>(
        list: crate::Unity::Collections::NativeList_1<T>,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            (crate::Unity::Collections::NativeList_1<T>),
                            (T),
                            crate::Unity::Collections::SortJob_2<
                                T,
                                crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<
                                    T,
                                >,
                            >,
                            1usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (list))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeList_1_U5<T, U>(
        list: crate::Unity::Collections::NativeList_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJob_2<T, U>>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeList_1<T>, U),
                            (T, U),
                            crate::Unity::Collections::SortJob_2<T, U>,
                            2usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (list, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeSlice_1_8<T>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            (crate::Unity::Collections::NativeSlice_1<T>),
                            (T),
                            crate::Unity::Collections::SortJob_2<
                                T,
                                crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<
                                    T,
                                >,
                            >,
                            1usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (slice))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_NativeSlice_1_U9<T, U>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJob_2<T, U>>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeSlice_1<T>, U),
                            (T, U),
                            crate::Unity::Collections::SortJob_2<T, U>,
                            2usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (slice, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_UnsafeList_1_6<T>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        >,
    >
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
                            (crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<
                                T,
                            >),
                            (T),
                            crate::Unity::Collections::SortJob_2<
                                T,
                                crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<
                                    T,
                                >,
                            >,
                            1usize,
                        >("SortJob")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SortJob", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "SortJob"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SortJob"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<
            T,
            crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (list))? };
        Ok(__cordl_ret.into())
    }
    pub fn SortJob_UnsafeList_1_U7<T, U>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::SortJob_2<T, U>>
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
                            crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
                            U,
                        ), (T, U), crate::Unity::Collections::SortJob_2<T, U>, 2usize>(
                            "SortJob"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SortJob",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "SortJob")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SortJob"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Collections::SortJob_2<T, U> =
            unsafe { cordl_method_info.invoke_unchecked((), (list, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_Il2CppObject_i32_0<T>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                        ), (T), quest_hook::libil2cpp::Void, 2usize>("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Sort",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Sort")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Sort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_Il2CppObject_i32_U1<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        length: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 3usize>(
                            "Sort"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Sort",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Sort")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Sort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, length, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeArray_1_2<T>(
        array: crate::Unity::Collections::NativeArray_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            (crate::Unity::Collections::NativeArray_1<T>),
                            (T),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeArray_1_U3<T, U>(
        array: crate::Unity::Collections::NativeArray_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeArray_1<T>, U),
                            (T, U),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeList_1_4<T>(
        list: crate::Unity::Collections::NativeList_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            (crate::Unity::Collections::NativeList_1<T>),
                            (T),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (list))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeList_1_U5<T, U>(
        list: crate::Unity::Collections::NativeList_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeList_1<T>, U),
                            (T, U),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (list, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeSlice_1_8<T>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            (crate::Unity::Collections::NativeSlice_1<T>),
                            (T),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (slice))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_NativeSlice_1_U9<T, U>(
        slice: crate::Unity::Collections::NativeSlice_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
            METHOD
                .get::<
                    (Self, (T, U)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::Unity::Collections::NativeSlice_1<T>, U),
                            (T, U),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T, U)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (slice, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_UnsafeList_1_6<T>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            (crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<
                                T,
                            >),
                            (T),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Sort")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Sort",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Sort"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Sort"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (list))? };
        Ok(__cordl_ret.into())
    }
    pub fn Sort_UnsafeList_1_U7<T, U>(
        list: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<T>,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 2usize>(
                            "Sort"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Sort",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Sort")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Sort"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (list, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn Swap<T>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lhs: i32,
        rhs: i32,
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                        ), (T), quest_hook::libil2cpp::Void, 3usize>("Swap")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Swap",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Swap")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Swap"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lhs, rhs))? };
        Ok(__cordl_ret.into())
    }
    pub fn SwapIfGreaterWithItems<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lhs: i32,
        rhs: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "SwapIfGreaterWithItems"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SwapIfGreaterWithItems",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "SwapIfGreaterWithItems"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SwapIfGreaterWithItems"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lhs, rhs, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SwapIfGreaterWithItemsStruct<T, U>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lhs: i32,
        rhs: i32,
        comp: U,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                            U,
                        ), (T, U), quest_hook::libil2cpp::Void, 4usize>(
                            "SwapIfGreaterWithItemsStruct",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SwapIfGreaterWithItemsStruct",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T, U)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "SwapIfGreaterWithItemsStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SwapIfGreaterWithItemsStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lhs, rhs, comp))? };
        Ok(__cordl_ret.into())
    }
    pub fn SwapStruct<T>(
        array: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        lhs: i32,
        rhs: i32,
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
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            i32,
                            i32,
                        ), (T), quest_hook::libil2cpp::Void, 3usize>(
                            "SwapStruct"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SwapStruct",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "SwapStruct"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "SwapStruct"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (array, lhs, rhs))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Collections::NativeSortExtension {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Collections::NativeSortExtension {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct NativeSortExtension_DefaultComparer_1<T: quest_hook::libil2cpp::Type> {
    __cordl_phantom_T: std::marker::PhantomData<T>,
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "Unity.Collections";
    const CLASS_NAME: &'static str = "NativeSortExtension/DefaultComparer`1";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Unity.Collections",
                "NativeSortExtension/DefaultComparer`1",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Unity.Collections", "NativeSortExtension/DefaultComparer`1"
                )
            })
            .make_generic::<(T)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "Unity.Collections", "NativeSortExtension/DefaultComparer`1"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "Unity.Collections", "NativeSortExtension/DefaultComparer`1"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Argument
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Parameter
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Returned
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Return
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSortExtension+DefaultComparer_1")]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::ThisArgument
    for crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
impl<T: quest_hook::libil2cpp::Type>
    crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>
{
    pub fn Compare(&mut self, x: T, y: T) -> quest_hook::libil2cpp::Result<i32>
    where
        T: quest_hook::libil2cpp::Type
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
                        .find_method::<(T, T), (), i32, 2usize>("Compare")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Compare",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, (x, y))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
impl<T: quest_hook::libil2cpp::Type> AsRef<crate::System::Collections::Generic::IComparer_1<T>>
    for quest_hook::libil2cpp::BoxedValue<
        crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
    >
{
    fn as_ref(&self) -> &crate::System::Collections::Generic::IComparer_1<T> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Collections+NativeSortExtension+DefaultComparer_1")]
impl<T: quest_hook::libil2cpp::Type> AsMut<crate::System::Collections::Generic::IComparer_1<T>>
    for quest_hook::libil2cpp::BoxedValue<
        crate::Unity::Collections::NativeSortExtension_DefaultComparer_1<T>,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::Collections::Generic::IComparer_1<T> {
        unsafe { std::mem::transmute(self) }
    }
}
