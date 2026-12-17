#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct RegisterNewMaterialsJob {
    pub instanceIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
    pub packedMaterialDatas: crate::Unity::Collections::NativeArray_1<
        crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
    >,
    pub batchIDs:
        crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchMaterialID>,
    pub batchMaterialHashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<
        crate::UnityEngine::EntityId,
        crate::UnityEngine::Rendering::BatchMaterialID,
    >,
    pub packedMaterialHashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<
        crate::UnityEngine::EntityId,
        crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData,
    >,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::RegisterNewMaterialsJob {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "RegisterNewMaterialsJob";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "RegisterNewMaterialsJob",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "RegisterNewMaterialsJob"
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Rendering::RegisterNewMaterialsJob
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Rendering::RegisterNewMaterialsJob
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Rendering::RegisterNewMaterialsJob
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::Rendering::RegisterNewMaterialsJob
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewMaterialsJob")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Rendering::RegisterNewMaterialsJob
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Rendering+RegisterNewMaterialsJob")]
impl crate::UnityEngine::Rendering::RegisterNewMaterialsJob {
    pub const k_BatchSize: i32 = 128i32;
    pub fn Execute(
        &mut self,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32), (), quest_hook::libil2cpp::Void, 1usize>("Execute")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Execute",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (index))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+Rendering+RegisterNewMaterialsJob")]
impl AsRef<crate::Unity::Jobs::IJobParallelFor>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::Rendering::RegisterNewMaterialsJob>
{
    fn as_ref(&self) -> &crate::Unity::Jobs::IJobParallelFor {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RegisterNewMaterialsJob")]
impl AsMut<crate::Unity::Jobs::IJobParallelFor>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::Rendering::RegisterNewMaterialsJob>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Jobs::IJobParallelFor {
        unsafe { std::mem::transmute(self) }
    }
}
