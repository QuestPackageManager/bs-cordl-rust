#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RadeonRaysAPI {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub buildBvh:
        quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::RadeonRays::HlbvhBuilder>,
    pub buildTopLevelBvh:
        quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder>,
    pub restructureBvh:
        quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::RadeonRays::RestructureBvh>,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.RadeonRays";
    const CLASS_NAME: &'static str = "RadeonRaysAPI";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.RadeonRays",
                "RadeonRaysAPI",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.RadeonRays", "RadeonRaysAPI"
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
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl std::ops::Deref for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI {
    pub fn BuildMeshAccelStruct(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        buildInfo: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
        buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
        scratchBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        result: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct,
        >,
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
                                crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
                                crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::GraphicsBuffer,
                                >,
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            5usize,
                        >("BuildMeshAccelStruct")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BuildMeshAccelStruct", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (cmd, buildInfo, buildFlags, scratchBuffer, result))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn BuildSceneAccelStruct(
        &mut self,
        cmd: quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        meshAccelStructsBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        instances: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::Instance>,
        >,
        scratchBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>
    {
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
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::GraphicsBuffer,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<
                                        crate::UnityEngine::Rendering::RadeonRays::Instance,
                                    >,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::GraphicsBuffer,
                                >,
                            ),
                            (),
                            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                            4usize,
                        >("BuildSceneAccelStruct")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BuildSceneAccelStruct", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (cmd, meshAccelStructsBuffer, instances, scratchBuffer),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn BvhInternalNodeSizeInBytes() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("BvhInternalNodeSizeInBytes")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BvhInternalNodeSizeInBytes",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn BvhInternalNodeSizeInDwords() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("BvhInternalNodeSizeInDwords")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BvhInternalNodeSizeInDwords",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn BvhLeafNodeSizeInBytes() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("BvhLeafNodeSizeInBytes")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BvhLeafNodeSizeInBytes",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn BvhLeafNodeSizeInDwords() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("BvhLeafNodeSizeInDwords")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BvhLeafNodeSizeInDwords",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn CreateSceneAccelStructBuffers(
        &mut self,
        meshAccelStructsBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
        tlasSizeInDwords: u32,
        instances: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::Instance>,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::UnityEngine::GraphicsBuffer,
                                >,
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<
                                        crate::UnityEngine::Rendering::RadeonRays::Instance,
                                    >,
                                >,
                            ),
                            (),
                            crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct,
                            3usize,
                        >("CreateSceneAccelStructBuffers")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateSceneAccelStructBuffers", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (meshAccelStructsBuffer, tlasSizeInDwords, instances))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Dispose(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Dispose")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Dispose",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetMeshBuildMemoryRequirements(
        &mut self,
        buildInfo: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
        buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::RadeonRays::MeshBuildMemoryRequirements,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
                                crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
                            ),
                            (),
                            crate::UnityEngine::Rendering::RadeonRays::MeshBuildMemoryRequirements,
                            2usize,
                        >("GetMeshBuildMemoryRequirements")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetMeshBuildMemoryRequirements", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::RadeonRays::MeshBuildMemoryRequirements =
            unsafe { cordl_method_info.invoke_unchecked(self, (buildInfo, buildFlags))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetSceneBuildMemoryRequirements(
        &mut self,
        instanceCount: u32,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::RadeonRays::SceneBuildMemoryRequirements,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (u32),
                            (),
                            crate::UnityEngine::Rendering::RadeonRays::SceneBuildMemoryRequirements,
                            1usize,
                        >("GetSceneBuildMemoryRequirements")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetSceneBuildMemoryRequirements", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::RadeonRays::SceneBuildMemoryRequirements =
            unsafe { cordl_method_info.invoke_unchecked(self, (instanceCount))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetSceneMemoryRequirements(
        &mut self,
        buildInfos: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
            >,
        >,
        buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::SceneMemoryRequirements,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo,
                                >,
                            >,
                            crate::UnityEngine::Rendering::RadeonRays::BuildFlags,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::UnityEngine::Rendering::RadeonRays::SceneMemoryRequirements,
                        >, 2usize>("GetSceneMemoryRequirements")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetSceneMemoryRequirements",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::RadeonRays::SceneMemoryRequirements,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (buildInfos, buildFlags))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetTraceMemoryRequirements(rayCount: u32) -> quest_hook::libil2cpp::Result<u64> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(u32), (), u64, 1usize>("GetTraceMemoryRequirements")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetTraceMemoryRequirements",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u64 = unsafe { cordl_method_info.invoke_unchecked((), (rayCount))? };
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl AsRef<crate::System::IDisposable>
    for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
impl AsMut<crate::System::IDisposable>
    for crate::UnityEngine::Rendering::RadeonRays::RadeonRaysAPI
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
