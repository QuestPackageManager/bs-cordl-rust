#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FileSystemEnumerable_1<TResult: quest_hook::libil2cpp::Type> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _enumerator: quest_hook::libil2cpp::Gc<
        crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>,
    >,
    pub _transform: quest_hook::libil2cpp::Gc<
        crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>,
    >,
    pub _options: quest_hook::libil2cpp::Gc<crate::System::IO::EnumerationOptions>,
    pub _directory: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _ShouldIncludePredicate_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
    >,
    pub _ShouldRecursePredicate_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
    >,
    __cordl_phantom_TResult: std::marker::PhantomData<TResult>,
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1")]
unsafe impl<TResult: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.IO.Enumeration";
    const CLASS_NAME: &'static str = "FileSystemEnumerable`1";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.IO.Enumeration",
                "FileSystemEnumerable`1",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.IO.Enumeration", "FileSystemEnumerable`1"
                )
            })
            .make_generic::<(TResult)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1"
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
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type>
    crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
    pub type DelegateEnumerator =
        crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>;
    #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
    pub type FindPredicate =
        crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>;
    #[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
    pub type FindTransform =
        crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>;
    pub fn GetEnumerator(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Collections::Generic::IEnumerator_1<TResult>>,
    >
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IEnumerator_1<TResult>,
                        >, 0usize>("GetEnumerator")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetEnumerator",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IEnumerator_1<TResult>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        directory: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        transform: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>,
        >,
        options: quest_hook::libil2cpp::Gc<crate::System::IO::EnumerationOptions>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<
                            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<
                                TResult,
                            >,
                        >,
                        quest_hook::libil2cpp::Gc<crate::System::IO::EnumerationOptions>,
                    ), (), (), 3usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (directory, transform, options))?
        };
        Ok(__cordl_object.into())
    }
    pub fn System_Collections_IEnumerable_GetEnumerator(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Collections::IEnumerator>,
    >
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, ()),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::IEnumerator,
                            >,
                            0usize,
                        >("System.Collections.IEnumerable.GetEnumerator")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "System.Collections.IEnumerable.GetEnumerator", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Collections::IEnumerator> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        directory: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        transform: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>,
        >,
        options: quest_hook::libil2cpp::Gc<crate::System::IO::EnumerationOptions>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, ()),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<
                                        TResult,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::IO::EnumerationOptions,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (directory, transform, options))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_ShouldIncludePredicate(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
        >,
    >
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<
                                TResult,
                            >,
                        >, 0usize>("get_ShouldIncludePredicate")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_ShouldIncludePredicate",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_ShouldRecursePredicate(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
        >,
    >
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<
                                TResult,
                            >,
                        >, 0usize>("get_ShouldRecursePredicate")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_ShouldRecursePredicate",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn set_ShouldIncludePredicate(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<
                                TResult,
                            >,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "set_ShouldIncludePredicate"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "set_ShouldIncludePredicate",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type>
    AsRef<crate::System::Collections::Generic::IEnumerable_1<TResult>>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_ref(&self) -> &crate::System::Collections::Generic::IEnumerable_1<TResult> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type>
    AsMut<crate::System::Collections::Generic::IEnumerable_1<TResult>>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_mut(&mut self) -> &mut crate::System::Collections::Generic::IEnumerable_1<TResult> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<crate::System::Collections::IEnumerable>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_ref(&self) -> &crate::System::Collections::IEnumerable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<crate::System::Collections::IEnumerable>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>
{
    fn as_mut(&mut self) -> &mut crate::System::Collections::IEnumerable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FileSystemEnumerable_1_DelegateEnumerator<TResult: quest_hook::libil2cpp::Type> {
    __cordl_parent: crate::System::IO::Enumeration::FileSystemEnumerator_1<TResult>,
    pub _enumerable:
        quest_hook::libil2cpp::Gc<crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>>,
    __cordl_phantom_TResult: std::marker::PhantomData<TResult>,
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
unsafe impl<TResult: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.IO.Enumeration";
    const CLASS_NAME: &'static str = "FileSystemEnumerable`1/DelegateEnumerator";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.IO.Enumeration",
                "FileSystemEnumerable`1/DelegateEnumerator",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/DelegateEnumerator"
                )
            })
            .make_generic::<(TResult)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/DelegateEnumerator"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/DelegateEnumerator"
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
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    type Target = crate::System::IO::Enumeration::FileSystemEnumerator_1<TResult>;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
impl<TResult: quest_hook::libil2cpp::Type>
    crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    pub fn New(
        enumerable: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(quest_hook::libil2cpp::Gc<
                        crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>,
                    >), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (enumerable))? };
        Ok(__cordl_object.into())
    }
    pub fn ShouldIncludeEntry(
        &mut self,
        entry: quest_hook::libil2cpp::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 9u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    9u16, "ShouldIncludeEntry"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn ShouldRecurseIntoEntry(
        &mut self,
        entry: quest_hook::libil2cpp::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 10u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    10u16, "ShouldRecurseIntoEntry"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn TransformEntry(
        &mut self,
        entry: quest_hook::libil2cpp::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>,
    ) -> quest_hook::libil2cpp::Result<TResult>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 11u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    11u16, "TransformEntry"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: TResult = unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        enumerable: quest_hook::libil2cpp::Gc<
            crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::System::IO::Enumeration::FileSystemEnumerable_1<TResult>,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (enumerable))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+DelegateEnumerator")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_DelegateEnumerator<TResult>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FileSystemEnumerable_1_FindPredicate<TResult: quest_hook::libil2cpp::Type> {
    __cordl_parent: crate::System::MulticastDelegate,
    __cordl_phantom_TResult: std::marker::PhantomData<TResult>,
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
unsafe impl<TResult: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.IO.Enumeration";
    const CLASS_NAME: &'static str = "FileSystemEnumerable`1/FindPredicate";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.IO.Enumeration",
                "FileSystemEnumerable`1/FindPredicate",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindPredicate"
                )
            })
            .make_generic::<(TResult)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindPredicate"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindPredicate"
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
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
impl<TResult: quest_hook::libil2cpp::Type>
    crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    pub fn Invoke(
        &mut self,
        entry: quest_hook::libil2cpp::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>,
    ) -> quest_hook::libil2cpp::Result<bool>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 13u16, "Invoke"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                        crate::System::IntPtr,
                    ), (), (), 2usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (object, method))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (object, method))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindPredicate")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindPredicate<TResult>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FileSystemEnumerable_1_FindTransform<TResult: quest_hook::libil2cpp::Type> {
    __cordl_parent: crate::System::MulticastDelegate,
    __cordl_phantom_TResult: std::marker::PhantomData<TResult>,
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
unsafe impl<TResult: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.IO.Enumeration";
    const CLASS_NAME: &'static str = "FileSystemEnumerable`1/FindTransform";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.IO.Enumeration",
                "FileSystemEnumerable`1/FindTransform",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindTransform"
                )
            })
            .make_generic::<(TResult)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindTransform"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "System.IO.Enumeration", "FileSystemEnumerable`1/FindTransform"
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
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
impl<TResult: quest_hook::libil2cpp::Type>
    crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    pub fn Invoke(
        &mut self,
        entry: quest_hook::libil2cpp::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>,
    ) -> quest_hook::libil2cpp::Result<TResult>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 13u16, "Invoke"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: TResult = unsafe { cordl_method_info.invoke_unchecked(self, (entry))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TResult: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, ())>(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                        crate::System::IntPtr,
                    ), (), (), 2usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (object, method))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TResult: quest_hook::libil2cpp::Type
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
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
                            crate::System::IntPtr,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (object, method))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEnumerable_1+FindTransform")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::IO::Enumeration::FileSystemEnumerable_1_FindTransform<TResult>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
