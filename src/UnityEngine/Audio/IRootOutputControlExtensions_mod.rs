#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct IRootOutputControlExtensions {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Audio::IRootOutputControlExtensions
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Audio";
    const CLASS_NAME: &'static str = "IRootOutputControlExtensions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Audio",
                "IRootOutputControlExtensions",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Audio", "IRootOutputControlExtensions"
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
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions")]
impl std::ops::Deref for crate::UnityEngine::Audio::IRootOutputControlExtensions {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions")]
impl std::ops::DerefMut for crate::UnityEngine::Audio::IRootOutputControlExtensions {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions")]
impl crate::UnityEngine::Audio::IRootOutputControlExtensions {
    #[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
    pub type JobStruct_2<
        TUserControl: quest_hook::libil2cpp::Type,
        TUserProcessor: quest_hook::libil2cpp::Type,
    > = crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >;
    pub fn GetReflectionData<TUserControl, TUserProcessor>(
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (TUserControl, TUserProcessor)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (TUserControl, TUserProcessor),
                            crate::System::IntPtr,
                            0usize,
                        >("GetReflectionData")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetReflectionData", 0usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(TUserControl, TUserProcessor)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "GetReflectionData"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "GetReflectionData"
                            )
                        })
                })
        };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::IRootOutputControlExtensions
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::IRootOutputControlExtensions
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct IRootOutputControlExtensions_JobStruct_2<
    TUserControl: quest_hook::libil2cpp::Type,
    TUserProcessor: quest_hook::libil2cpp::Type,
> {
    __cordl_phantom_TUserControl: std::marker::PhantomData<TUserControl>,
    __cordl_phantom_TUserProcessor: std::marker::PhantomData<TUserProcessor>,
}
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Audio";
    const CLASS_NAME: &'static str = "IRootOutputControlExtensions/JobStruct`2";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Audio",
                "IRootOutputControlExtensions/JobStruct`2",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2"
                )
            })
            .make_generic::<(TUserControl, TUserProcessor)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2"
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
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Return
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2")]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2<
        TUserControl,
        TUserProcessor,
    >
{
    #[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage")]
    pub type ControlStorage =
        crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
            TUserControl,
            TUserProcessor,
        >;
    #[cfg(
        feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
    )]
    pub type ExecuteJobFunction =
        crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
            TUserControl,
            TUserProcessor,
        >;
    pub fn Execute(
        storage: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
                TUserControl,
                TUserProcessor,
            >,
        >,
        additionalPtr: crate::System::IntPtr,
        additionalPtr2: crate::System::IntPtr,
        ranges: quest_hook::libil2cpp::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>,
        jobIndex: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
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
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
                                        TUserControl,
                                        TUserProcessor,
                                    >,
                                >,
                                crate::System::IntPtr,
                                crate::System::IntPtr,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::Unity::Jobs::LowLevel::Unsafe::JobRanges,
                                >,
                                i32,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            5usize,
                        >("Execute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Execute", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (storage, additionalPtr, additionalPtr2, ranges, jobIndex),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Initialize() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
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
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "Initialize",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Initialize",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct IRootOutputControlExtensions_JobStruct_2_ControlStorage<
    TUserControl: quest_hook::libil2cpp::Type,
    TUserProcessor: quest_hook::libil2cpp::Type,
> {
    pub HeaderAndProcessor:
        crate::UnityEngine::Audio::IRootOutputProcessorExtensions_JobStruct_1_Storage<
            TUserProcessor,
        >,
    pub UserControl: TUserControl,
    __cordl_phantom_TUserControl: std::marker::PhantomData<TUserControl>,
    __cordl_phantom_TUserProcessor: std::marker::PhantomData<TUserProcessor>,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Audio";
    const CLASS_NAME: &'static str = "IRootOutputControlExtensions/JobStruct`2/ControlStorage";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Audio",
                "IRootOutputControlExtensions/JobStruct`2/ControlStorage",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2/ControlStorage"
                )
            })
            .make_generic::<(TUserControl, TUserProcessor)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2/ControlStorage"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.Audio", "IRootOutputControlExtensions/JobStruct`2/ControlStorage"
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Return
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ControlStorage")]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
        TUserControl,
        TUserProcessor,
    >
{
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
    TUserControl: quest_hook::libil2cpp::Type,
    TUserProcessor: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::System::MulticastDelegate,
    __cordl_phantom_TUserControl: std::marker::PhantomData<TUserControl>,
    __cordl_phantom_TUserProcessor: std::marker::PhantomData<TUserProcessor>,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
unsafe impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    quest_hook::libil2cpp::Type
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Audio";
    const CLASS_NAME: &'static str = "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Audio",
                "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Audio",
                    "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction"
                )
            })
            .make_generic::<(TUserControl, TUserProcessor)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "UnityEngine.Audio",
                    "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "UnityEngine.Audio",
                    "IRootOutputControlExtensions/JobStruct`2/ExecuteJobFunction"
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
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction")]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    std::ops::Deref
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction")]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    std::ops::DerefMut
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction")]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    pub fn BeginInvoke(
        &mut self,
        storage: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
                TUserControl,
                TUserProcessor,
            >,
        >,
        additionalPtr: crate::System::IntPtr,
        additionalPtr2: crate::System::IntPtr,
        ranges: quest_hook::libil2cpp::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>,
        jobIndex: i32,
        callback: quest_hook::libil2cpp::Gc<crate::System::AsyncCallback>,
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    14u16, "BeginInvoke"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult> = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    storage,
                    additionalPtr,
                    additionalPtr2,
                    ranges,
                    jobIndex,
                    callback,
                    object,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn EndInvoke(
        &mut self,
        storage: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
                TUserControl,
                TUserProcessor,
            >,
        >,
        ranges: quest_hook::libil2cpp::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>,
        result: quest_hook::libil2cpp::Gc<crate::System::IAsyncResult>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    15u16, "EndInvoke"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (storage, ranges, result))? };
        Ok(__cordl_ret.into())
    }
    pub fn Invoke(
        &mut self,
        storage: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ControlStorage<
                TUserControl,
                TUserProcessor,
            >,
        >,
        additionalPtr: crate::System::IntPtr,
        additionalPtr2: crate::System::IntPtr,
        ranges: quest_hook::libil2cpp::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>,
        jobIndex: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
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
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (storage, additionalPtr, additionalPtr2, ranges, jobIndex),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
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
        TUserControl: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TUserProcessor: quest_hook::libil2cpp::Type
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
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Audio+IRootOutputControlExtensions+JobStruct_2+ExecuteJobFunction"
)]
impl<TUserControl: quest_hook::libil2cpp::Type, TUserProcessor: quest_hook::libil2cpp::Type>
    AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Audio::IRootOutputControlExtensions_JobStruct_2_ExecuteJobFunction<
        TUserControl,
        TUserProcessor,
    >
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
