#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct AllocateBinsPerBatch {
    pub binningConfig: crate::UnityEngine::Rendering::BinningConfig,
    pub drawBatches:
        crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawBatch>,
    pub drawInstanceIndices: crate::Unity::Collections::NativeArray_1<i32>,
    pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
    pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
    pub rendererMeshLodSettings: crate::Unity::Collections::NativeArray_1<u8>,
    pub batchBinAllocOffsets: crate::Unity::Collections::NativeArray_1<i32>,
    pub batchBinCounts: crate::Unity::Collections::NativeArray_1<i32>,
    pub binAllocCounter: crate::Unity::Collections::NativeArray_1<i32>,
    pub binConfigIndices: crate::Unity::Collections::NativeArray_1<i16>,
    pub binVisibleInstanceCounts: crate::Unity::Collections::NativeArray_1<i32>,
    pub debugCounterIndexBase: i32,
    pub splitDebugCounters: crate::Unity::Collections::NativeArray_1<i32>,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::Rendering::AllocateBinsPerBatch {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering";
    const CLASS_NAME: &'static str = "AllocateBinsPerBatch";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering",
                "AllocateBinsPerBatch",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering", "AllocateBinsPerBatch"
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Rendering::AllocateBinsPerBatch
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Rendering::AllocateBinsPerBatch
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Rendering::AllocateBinsPerBatch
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::Return for crate::UnityEngine::Rendering::AllocateBinsPerBatch {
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AllocateBinsPerBatch")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Rendering::AllocateBinsPerBatch
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Rendering+AllocateBinsPerBatch")]
impl crate::UnityEngine::Rendering::AllocateBinsPerBatch {
    pub fn Execute(
        &mut self,
        batchIndex: i32,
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
            unsafe { cordl_method_info.invoke_unchecked(self, (batchIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetPrimitiveCount(
        indexCount: i32,
        topology: crate::UnityEngine::MeshTopology,
        nativeQuads: bool,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (i32, crate::UnityEngine::MeshTopology, bool),
                            (),
                            i32,
                            3usize,
                        >("GetPrimitiveCount")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetPrimitiveCount", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (indexCount, topology, nativeQuads))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsInstanceFlipped(&mut self, rendererIndex: i32) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32), (), bool, 1usize>("IsInstanceFlipped")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsInstanceFlipped",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (rendererIndex))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsMeshLodVisible(
        &mut self,
        batchLodLevel: i32,
        rendererIndex: i32,
        supportsCrossFade: bool,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32, i32, bool), (), bool, 3usize>("IsMeshLodVisible")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "IsMeshLodVisible",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (batchLodLevel, rendererIndex, supportsCrossFade))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+Rendering+AllocateBinsPerBatch")]
impl AsRef<crate::Unity::Jobs::IJobParallelFor>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::Rendering::AllocateBinsPerBatch>
{
    fn as_ref(&self) -> &crate::Unity::Jobs::IJobParallelFor {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+AllocateBinsPerBatch")]
impl AsMut<crate::Unity::Jobs::IJobParallelFor>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::Rendering::AllocateBinsPerBatch>
{
    fn as_mut(&mut self) -> &mut crate::Unity::Jobs::IJobParallelFor {
        unsafe { std::mem::transmute(self) }
    }
}
