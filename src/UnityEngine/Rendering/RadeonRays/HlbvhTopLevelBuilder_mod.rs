#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct HlbvhTopLevelBuilder {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub shaderBuildHlbvh: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeShader>,
    pub kernelInit: i32,
    pub kernelCalculateAabb: i32,
    pub kernelCalculateMortonCodes: i32,
    pub kernelBuildTreeBottomUp: i32,
    pub radixSort: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::RadeonRays::RadixSort>,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.RadeonRays";
    const CLASS_NAME: &'static str = "HlbvhTopLevelBuilder";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.RadeonRays",
                "HlbvhTopLevelBuilder",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.RadeonRays", "HlbvhTopLevelBuilder"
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
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
impl std::ops::Deref for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
impl crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder {
    pub const kGroupSize: u32 = 256u32;
    pub const kTrianglesPerGroup: u32 = 2048u32;
    pub const kTrianglesPerThread: u32 = 8u32;
    #[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout")]
    pub type ScratchBufferLayout =
        crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout;
    pub fn AllocateResultBuffers(
        &mut self,
        instanceCount: u32,
        accelStruct: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            u32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "AllocateResultBuffers"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AllocateResultBuffers",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (instanceCount, accelStruct))? };
        Ok(__cordl_ret.into())
    }
    pub fn BindKernelArguments(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        kernel: i32,
        scratch: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        scratchLayout: crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout,
        accelStruct: crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
        setSortedCodes: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::Rendering::CommandBuffer,
                                >,
                                i32,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::GraphicsBuffer,
                                >,
                                crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout,
                                crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                                bool,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            6usize,
                        >("BindKernelArguments")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BindKernelArguments", 6usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    cmd,
                    kernel,
                    scratch,
                    scratchLayout,
                    accelStruct,
                    setSortedCodes,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreateEmpty(
        &mut self,
        accelStruct: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "CreateEmpty"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "CreateEmpty",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (accelStruct))? };
        Ok(__cordl_ret.into())
    }
    pub fn Execute(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        scratch: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        accelStruct: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(
                            "Execute"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Execute",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (cmd, scratch, accelStruct))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetBvhNodeCount(leafCount: u32) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(u32), (), u32, 1usize>("GetBvhNodeCount")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetBvhNodeCount",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 = unsafe { cordl_method_info.invoke_unchecked((), (leafCount))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetScratchDataSizeInDwords(
        &mut self,
        instanceCount: u32,
    ) -> quest_hook::libil2cpp::Result<u64> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(u32), (), u64, 1usize>("GetScratchDataSizeInDwords")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetScratchDataSizeInDwords",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u64 =
            unsafe { cordl_method_info.invoke_unchecked(self, (instanceCount))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        shaders: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(quest_hook::libil2cpp::Gc<
                        crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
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
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (shaders))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        shaders: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders,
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
            unsafe { cordl_method_info.invoke_unchecked(self, (shaders))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct HlbvhTopLevelBuilder_ScratchBufferLayout {
    pub Aabb: u32,
    pub MortonCodes: u32,
    pub PrimitiveRefs: u32,
    pub SortedMortonCodes: u32,
    pub SortedPrimitiveRefs: u32,
    pub SortMemory: u32,
    pub InternalNodeRange: u32,
    pub TotalSize: u32,
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.RadeonRays";
    const CLASS_NAME: &'static str = "HlbvhTopLevelBuilder/ScratchBufferLayout";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.RadeonRays",
                "HlbvhTopLevelBuilder/ScratchBufferLayout",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.RadeonRays", "HlbvhTopLevelBuilder/ScratchBufferLayout"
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
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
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
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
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
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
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
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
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
    feature = "cordl_class_UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+HlbvhTopLevelBuilder+ScratchBufferLayout")]
impl crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout {
    pub fn Create(
        instanceCount: u32,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (u32),
                            (),
                            crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout,
                            1usize,
                        >("Create")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Create",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder_ScratchBufferLayout = unsafe {
            cordl_method_info.invoke_unchecked((), (instanceCount))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Reserve(&mut self, _cordl_size: u32) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(u32), (), u32, 1usize>("Reserve")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Reserve",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 = unsafe { cordl_method_info.invoke_unchecked(self, (_cordl_size))? };
        Ok(__cordl_ret.into())
    }
}
