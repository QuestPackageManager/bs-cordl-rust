#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct IJobParallelForTransformExtensions {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Jobs";
    const CLASS_NAME: &'static str = "IJobParallelForTransformExtensions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Jobs",
                "IJobParallelForTransformExtensions",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Jobs", "IJobParallelForTransformExtensions"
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
#[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions")]
impl std::ops::Deref for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions")]
impl std::ops::DerefMut for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions")]
impl crate::UnityEngine::Jobs::IJobParallelForTransformExtensions {
    #[cfg(
        feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
    )]
    pub type TransformParallelForLoopStruct_1<T: quest_hook::libil2cpp::Type> = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
        T,
    >;
    pub fn GetReflectionData<T>() -> quest_hook::libil2cpp::Result<crate::System::IntPtr>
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
                        .find_static_method::<(), (T), crate::System::IntPtr, 0usize>(
                            "GetReflectionData",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetReflectionData",
                                0usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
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
    pub fn Schedule<T>(
        jobData: T,
        transforms: crate::UnityEngine::Jobs::TransformAccessArray,
        dependsOn: crate::Unity::Jobs::JobHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Jobs::JobHandle>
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
                            T,
                            crate::UnityEngine::Jobs::TransformAccessArray,
                            crate::Unity::Jobs::JobHandle,
                        ), (T), crate::Unity::Jobs::JobHandle, 3usize>(
                            "Schedule"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Schedule",
                                3usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Schedule")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Schedule"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Jobs::JobHandle =
            unsafe { cordl_method_info.invoke_unchecked((), (jobData, transforms, dependsOn))? };
        Ok(__cordl_ret.into())
    }
    pub fn ScheduleReadOnly<T>(
        jobData: T,
        transforms: crate::UnityEngine::Jobs::TransformAccessArray,
        batchSize: i32,
        dependsOn: crate::Unity::Jobs::JobHandle,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Jobs::JobHandle>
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
                            T,
                            crate::UnityEngine::Jobs::TransformAccessArray,
                            i32,
                            crate::Unity::Jobs::JobHandle,
                        ), (T), crate::Unity::Jobs::JobHandle, 4usize>(
                            "ScheduleReadOnly"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ScheduleReadOnly",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ScheduleReadOnly"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ScheduleReadOnly"
                        )
                    })
            })
        };
        let __cordl_ret: crate::Unity::Jobs::JobHandle = unsafe {
            cordl_method_info.invoke_unchecked((), (jobData, transforms, batchSize, dependsOn))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T: quest_hook::libil2cpp::Type,
> {
    __cordl_phantom_T: std::marker::PhantomData<T>,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Jobs";
    const CLASS_NAME: &'static str = "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<
            quest_hook::libil2cpp::Il2CppClass,
        > = quest_hook::libil2cpp::GenericCache::new();
        CLASS
            .get::<
                Self,
            >(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Jobs",
                        "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1"
                        )
                    })
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic class {}.{}: {e:?}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic class instantiation returned no class for {}.{}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Argument
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Parameter
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Returned
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Return
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<
    T,
> {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1"
)]
impl<T: quest_hook::libil2cpp::Type>
    crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1<T>
{
    #[cfg(
        feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
    )]
    pub type ExecuteJobFunction = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
        T,
    >;
    #[cfg(
        feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
    )]
    pub type TransformJobData = crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
        T,
    >;
    pub fn Execute(
        jobData: quest_hook::libil2cpp::ByRefMut<T>,
        jobData2: crate::System::IntPtr,
        bufferRangePatchData: crate::System::IntPtr,
        ranges: quest_hook::libil2cpp::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobRanges>,
        jobIndex: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<T>,
                            crate::System::IntPtr,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::Unity::Jobs::LowLevel::Unsafe::JobRanges,
                            >,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "Execute"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Execute",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (jobData, jobData2, bufferRangePatchData, ranges, jobIndex),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Initialize() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T: quest_hook::libil2cpp::Type,
> {
    __cordl_parent: crate::System::MulticastDelegate,
    __cordl_phantom_T: std::marker::PhantomData<T>,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Jobs";
    const CLASS_NAME: &'static str = "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<
            quest_hook::libil2cpp::Il2CppClass,
        > = quest_hook::libil2cpp::GenericCache::new();
        CLASS
            .get::<
                Self,
            >(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Jobs",
                        "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction"
                        )
                    })
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic class {}.{}: {e:?}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic class instantiation returned no class for {}.{}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/ExecuteJobFunction"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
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
#[cfg(
    feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
impl<T: quest_hook::libil2cpp::Type> std::ops::Deref
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    type Target = crate::System::MulticastDelegate;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
impl<T: quest_hook::libil2cpp::Type> std::ops::DerefMut
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
impl<
    T: quest_hook::libil2cpp::Type,
> crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    pub fn Invoke(
        &mut self,
        jobData: quest_hook::libil2cpp::ByRefMut<T>,
        additionalPtr: crate::System::IntPtr,
        bufferRangePatchData: crate::System::IntPtr,
        ranges: quest_hook::libil2cpp::ByRefMut<
            crate::Unity::Jobs::LowLevel::Unsafe::JobRanges,
        >,
        jobIndex: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        T: quest_hook::libil2cpp::Type + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument + quest_hook::libil2cpp::Returned,
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 13u16, "Invoke")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    self,
                    (jobData, additionalPtr, bufferRangePatchData, ranges, jobIndex),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>>
    where
        T: quest_hook::libil2cpp::Type + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument + quest_hook::libil2cpp::Returned,
    {
        let __cordl_object: &mut Self = <Self as quest_hook::libil2cpp::Type>::class()
            .instantiate();
        let __cordl_ctor = {
            static METHOD: quest_hook::libil2cpp::GenericCache<
                quest_hook::libil2cpp::MethodInfo,
            > = quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, ()),
                >(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            (),
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (object, method))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        object: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        method: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void>
    where
        T: quest_hook::libil2cpp::Type + quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<
                quest_hook::libil2cpp::MethodInfo,
            > = quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, ()),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::System::IntPtr,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (object, method))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
impl<T: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+ExecuteJobFunction"
)]
impl<T: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_ExecuteJobFunction<
    T,
> {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T: quest_hook::libil2cpp::Type,
> {
    pub TransformAccessArray: crate::System::IntPtr,
    pub IsReadOnly: i32,
    __cordl_phantom_T: std::marker::PhantomData<T>,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Jobs";
    const CLASS_NAME: &'static str = "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<
            quest_hook::libil2cpp::Il2CppClass,
        > = quest_hook::libil2cpp::GenericCache::new();
        CLASS
            .get::<
                Self,
            >(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.Jobs",
                        "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData"
                        )
                    })
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic class {}.{}: {e:?}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic class instantiation returned no class for {}.{}",
                            "UnityEngine.Jobs",
                            "IJobParallelForTransformExtensions/TransformParallelForLoopStruct`1/TransformJobData"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Argument
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Parameter
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Returned
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Return
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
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
    feature = "cordl_class_UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
unsafe impl<T: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+Jobs+IJobParallelForTransformExtensions+TransformParallelForLoopStruct_1+TransformJobData"
)]
impl<
    T: quest_hook::libil2cpp::Type,
> crate::UnityEngine::Jobs::IJobParallelForTransformExtensions_TransformParallelForLoopStruct_1_TransformJobData<
    T,
> {}
