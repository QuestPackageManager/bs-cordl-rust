#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct TerrainToMesh {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.UnifiedRayTracing";
    const CLASS_NAME: &'static str = "TerrainToMesh";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.UnifiedRayTracing",
                "TerrainToMesh",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.UnifiedRayTracing", "TerrainToMesh"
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
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
impl std::ops::Deref for crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
impl std::ops::DerefMut for crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
impl crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh {
    pub fn ConvertAsync_Terrain0(
        terrain: quest_hook::libil2cpp::Gc<crate::UnityEngine::Terrain>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Terrain>),
                            (),
                            crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
                            1usize,
                        >("ConvertAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertAsync", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest = unsafe {
            cordl_method_info.invoke_unchecked((), (terrain))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ConvertAsync_i32_i32_Il2CppArray_Vector3_i32_i32_Il2CppArray1(
        heightmapWidth: i32,
        heightmapHeight: i32,
        heightmapData: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i16>>,
        heightmapScale: crate::UnityEngine::Vector3,
        holeWidth: i32,
        holeHeight: i32,
        holedata: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u8>>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                i32,
                                i32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<i16>,
                                >,
                                crate::UnityEngine::Vector3,
                                i32,
                                i32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppArray<u8>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
                            7usize,
                        >("ConvertAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ConvertAsync", 7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest = unsafe {
            cordl_method_info
                .invoke_unchecked(
                    (),
                    (
                        heightmapWidth,
                        heightmapHeight,
                        heightmapData,
                        heightmapScale,
                        holeWidth,
                        holeHeight,
                        holedata,
                    ),
                )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Convert_Terrain0(
        terrain: quest_hook::libil2cpp::Gc<crate::UnityEngine::Terrain>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Terrain>),
                            (),
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            1usize,
                        >("Convert")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Convert", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh> =
            unsafe { cordl_method_info.invoke_unchecked((), (terrain))? };
        Ok(__cordl_ret.into())
    }
    pub fn Convert_i32_i32_Il2CppArray_Vector3_i32_i32_Il2CppArray1(
        heightmapWidth: i32,
        heightmapHeight: i32,
        heightmapData: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i16>>,
        heightmapScale: crate::UnityEngine::Vector3,
        holeWidth: i32,
        holeHeight: i32,
        holedata: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u8>>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i16>>,
                            crate::UnityEngine::Vector3,
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u8>>,
                        ), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>, 7usize>(
                            "Convert",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Convert",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh> = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    heightmapWidth,
                    heightmapHeight,
                    heightmapData,
                    heightmapScale,
                    holeWidth,
                    holeHeight,
                    holedata,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn MakeAsyncTerrainToMeshRequest(
        width: i32,
        height: i32,
        heightmapScale: crate::UnityEngine::Vector3,
        heightmap: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::RankedArray<f32, 2>>,
        holes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::RankedArray<bool, 2>>,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                i32,
                                i32,
                                crate::UnityEngine::Vector3,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::RankedArray<f32, 2>,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::RankedArray<bool, 2>,
                                >,
                            ),
                            (),
                            crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest,
                            5usize,
                        >("MakeAsyncTerrainToMeshRequest")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "MakeAsyncTerrainToMeshRequest", 5usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest = unsafe {
            cordl_method_info
                .invoke_unchecked((), (width, height, heightmapScale, heightmap, holes))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainToMesh
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
