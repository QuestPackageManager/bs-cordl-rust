#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MemoryMarshal")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MemoryMarshal {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MemoryMarshal")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Runtime::InteropServices::MemoryMarshal {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Runtime.InteropServices";
    const CLASS_NAME: &'static str = "MemoryMarshal";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Runtime.InteropServices",
                "MemoryMarshal",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Runtime.InteropServices", "MemoryMarshal"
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
#[cfg(feature = "System+Runtime+InteropServices+MemoryMarshal")]
impl std::ops::Deref for crate::System::Runtime::InteropServices::MemoryMarshal {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+InteropServices+MemoryMarshal")]
impl std::ops::DerefMut for crate::System::Runtime::InteropServices::MemoryMarshal {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+InteropServices+MemoryMarshal")]
impl crate::System::Runtime::InteropServices::MemoryMarshal {
    pub fn AsBytes_ReadOnlySpan_1_1<T>(
        span: crate::System::ReadOnlySpan_1<T>,
    ) -> quest_hook::libil2cpp::Result<crate::System::ReadOnlySpan_1<u8>>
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
                            (crate::System::ReadOnlySpan_1<T>),
                            (T),
                            crate::System::ReadOnlySpan_1<u8>,
                            1usize,
                        >("AsBytes")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AsBytes", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "AsBytes"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AsBytes"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<u8> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn AsBytes_Span_1_0<T>(
        span: crate::System::Span_1<T>,
    ) -> quest_hook::libil2cpp::Result<crate::System::Span_1<u8>>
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
                            (crate::System::Span_1<T>),
                            (T),
                            crate::System::Span_1<u8>,
                            1usize,
                        >("AsBytes")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AsBytes", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "AsBytes"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AsBytes"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::Span_1<u8> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn AsMemory<T>(
        memory: crate::System::ReadOnlyMemory_1<T>,
    ) -> quest_hook::libil2cpp::Result<crate::System::Memory_1<T>>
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
                            (crate::System::ReadOnlyMemory_1<T>),
                            (T),
                            crate::System::Memory_1<T>,
                            1usize,
                        >("AsMemory")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AsMemory", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "AsMemory"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "AsMemory"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::Memory_1<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (memory))? };
        Ok(__cordl_ret.into())
    }
    pub fn Cast<TFrom, TTo>(
        span: crate::System::Span_1<TFrom>,
    ) -> quest_hook::libil2cpp::Result<crate::System::Span_1<TTo>>
    where
        TFrom: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TTo: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TFrom, TTo)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::Span_1<TFrom>),
                            (TFrom, TTo),
                            crate::System::Span_1<TTo>,
                            1usize,
                        >("Cast")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Cast",
                                1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TFrom, TTo)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Cast"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Cast"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::Span_1<TTo> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateReadOnlySpan<T>(
        reference: quest_hook::libil2cpp::ByRefMut<T>,
        length: i32,
    ) -> quest_hook::libil2cpp::Result<crate::System::ReadOnlySpan_1<T>>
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
                            crate::System::ReadOnlySpan_1<T>,
                            2usize,
                        >("CreateReadOnlySpan")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateReadOnlySpan", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "CreateReadOnlySpan"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "CreateReadOnlySpan"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (reference, length))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetNonNullPinnableReference_ReadOnlySpan_1_1<T>(
        span: crate::System::ReadOnlySpan_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::ByRefMut<T>>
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
                            (crate::System::ReadOnlySpan_1<T>),
                            (T),
                            quest_hook::libil2cpp::ByRefMut<T>,
                            1usize,
                        >("GetNonNullPinnableReference")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetNonNullPinnableReference", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "GetNonNullPinnableReference"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "GetNonNullPinnableReference"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetNonNullPinnableReference_Span_1_0<T>(
        span: crate::System::Span_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::ByRefMut<T>>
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
                            (crate::System::Span_1<T>),
                            (T),
                            quest_hook::libil2cpp::ByRefMut<T>,
                            1usize,
                        >("GetNonNullPinnableReference")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetNonNullPinnableReference", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "GetNonNullPinnableReference"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "GetNonNullPinnableReference"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetReference_ReadOnlySpan_1_1<T>(
        span: crate::System::ReadOnlySpan_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::ByRefMut<T>>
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
                            (crate::System::ReadOnlySpan_1<T>),
                            (T),
                            quest_hook::libil2cpp::ByRefMut<T>,
                            1usize,
                        >("GetReference")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetReference", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "GetReference"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "GetReference"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetReference_Span_1_0<T>(
        span: crate::System::Span_1<T>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::ByRefMut<T>>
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
                            (crate::System::Span_1<T>),
                            (T),
                            quest_hook::libil2cpp::ByRefMut<T>,
                            1usize,
                        >("GetReference")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetReference", 1usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "GetReference"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "GetReference"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::ByRefMut<T> =
            unsafe { cordl_method_info.invoke_unchecked((), (span))? };
        Ok(__cordl_ret.into())
    }
    pub fn TryGetArray<T>(
        memory: crate::System::ReadOnlyMemory_1<T>,
        segment: quest_hook::libil2cpp::ByRefMut<crate::System::ArraySegment_1<T>>,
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
                            crate::System::ReadOnlyMemory_1<T>,
                            quest_hook::libil2cpp::ByRefMut<crate::System::ArraySegment_1<T>>,
                        ), (T), bool, 2usize>("TryGetArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TryGetArray",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "TryGetArray"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "TryGetArray"
                        )
                    })
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked((), (memory, segment))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MemoryMarshal")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::InteropServices::MemoryMarshal
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MemoryMarshal")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::InteropServices::MemoryMarshal
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
