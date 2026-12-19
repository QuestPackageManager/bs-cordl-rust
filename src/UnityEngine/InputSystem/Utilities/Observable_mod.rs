#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observable")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct Observable {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observable")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::InputSystem::Utilities::Observable {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.InputSystem.Utilities";
    const CLASS_NAME: &'static str = "Observable";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.InputSystem.Utilities",
                "Observable",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.InputSystem.Utilities", "Observable"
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
#[cfg(feature = "UnityEngine+InputSystem+Utilities+Observable")]
impl std::ops::Deref for crate::UnityEngine::InputSystem::Utilities::Observable {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+InputSystem+Utilities+Observable")]
impl std::ops::DerefMut for crate::UnityEngine::InputSystem::Utilities::Observable {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+InputSystem+Utilities+Observable")]
impl crate::UnityEngine::InputSystem::Utilities::Observable {
    pub fn Call<TValue>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
        action: quest_hook::libil2cpp::Gc<crate::System::Action_1<TValue>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::System::IDisposable>>
    where
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TValue))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
                            quest_hook::libil2cpp::Gc<crate::System::Action_1<TValue>>,
                        ), (TValue), quest_hook::libil2cpp::Gc<crate::System::IDisposable>, 2usize>(
                            "Call",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Call",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TValue)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Call")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Call"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IDisposable> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, action))? };
        Ok(__cordl_ret.into())
    }
    pub fn CallOnce<TValue>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
        action: quest_hook::libil2cpp::Gc<crate::System::Action_1<TValue>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::System::IDisposable>>
    where
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TValue))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
                            quest_hook::libil2cpp::Gc<crate::System::Action_1<TValue>>,
                        ), (TValue), quest_hook::libil2cpp::Gc<crate::System::IDisposable>, 2usize>(
                            "CallOnce",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CallOnce",
                                2usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TValue)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "CallOnce")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "CallOnce"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IDisposable> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, action))? };
        Ok(__cordl_ret.into())
    }
    pub fn ForDevice_IObservable_1_1<TDevice>(
        source: quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        >,
    >
    where
        TDevice: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TDevice))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::Gc<
                            crate::System::IObservable_1<
                                crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
                            >,
                        >), (TDevice), quest_hook::libil2cpp::Gc<
                            crate::System::IObservable_1<
                                crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
                            >,
                        >, 1usize>("ForDevice")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ForDevice",
                                1usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TDevice)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ForDevice"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ForDevice"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (source))? };
        Ok(__cordl_ret.into())
    }
    pub fn ForDevice_InputDevice0(
        source: quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        >,
        device: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputDevice>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::IObservable_1<
                                    crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputDevice>,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::IObservable_1<
                                crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
                            >,
                        >, 2usize>("ForDevice")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ForDevice",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        > = unsafe { cordl_method_info.invoke_unchecked((), (source, device))? };
        Ok(__cordl_ret.into())
    }
    pub fn Select<TSource, TResult>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TSource>>,
        filter: quest_hook::libil2cpp::Gc<crate::System::Func_2<TSource, TResult>>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TResult>>,
    >
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TSource, TResult)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IObservable_1<TSource>,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Func_2<TSource, TResult>,
                                >,
                            ),
                            (TSource, TResult),
                            quest_hook::libil2cpp::Gc<
                                crate::System::IObservable_1<TResult>,
                            >,
                            2usize,
                        >("Select")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Select",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TSource, TResult)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Select"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Select"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TResult>> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, filter))? };
        Ok(__cordl_ret.into())
    }
    pub fn SelectMany<TSource, TResult>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TSource>>,
        filter: quest_hook::libil2cpp::Gc<
            crate::System::Func_2<
                TSource,
                quest_hook::libil2cpp::Gc<
                    crate::System::Collections::Generic::IEnumerable_1<TResult>,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TResult>>,
    >
    where
        TSource: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TSource, TResult)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IObservable_1<TSource>,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Func_2<
                                        TSource,
                                        quest_hook::libil2cpp::Gc<
                                            crate::System::Collections::Generic::IEnumerable_1<TResult>,
                                        >,
                                    >,
                                >,
                            ),
                            (TSource, TResult),
                            quest_hook::libil2cpp::Gc<
                                crate::System::IObservable_1<TResult>,
                            >,
                            2usize,
                        >("SelectMany")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SelectMany", 2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TSource, TResult)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "SelectMany"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "SelectMany"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TResult>> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, filter))? };
        Ok(__cordl_ret.into())
    }
    pub fn Take<TValue>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
        count: i32,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
    >
    where
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TValue)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IObservable_1<TValue>,
                                >,
                                i32,
                            ),
                            (TValue),
                            quest_hook::libil2cpp::Gc<
                                crate::System::IObservable_1<TValue>,
                            >,
                            2usize,
                        >("Take")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Take",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TValue)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Take"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Take"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, count))? };
        Ok(__cordl_ret.into())
    }
    pub fn Where<TValue>(
        source: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
        predicate: quest_hook::libil2cpp::Gc<crate::System::Func_2<TValue, bool>>,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>>,
    >
    where
        TValue: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TValue)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IObservable_1<TValue>,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Func_2<TValue, bool>,
                                >,
                            ),
                            (TValue),
                            quest_hook::libil2cpp::Gc<
                                crate::System::IObservable_1<TValue>,
                            >,
                            2usize,
                        >("Where")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Where",
                                2usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TValue)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}", "Where"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "Where"
                            )
                        })
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IObservable_1<TValue>> =
            unsafe { cordl_method_info.invoke_unchecked((), (source, predicate))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observable")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::InputSystem::Utilities::Observable
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observable")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::InputSystem::Utilities::Observable
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
