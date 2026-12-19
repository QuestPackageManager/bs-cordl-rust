#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
impl std::ops::DerefMut for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
    pub type DrawerGroup = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup;
    pub fn BIRP_RenderAllWorlds(
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("BIRP_RenderAllWorlds")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "BIRP_RenderAllWorlds", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (camera))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetCameraViewAABB(
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB,
                            1usize,
                        >("GetCameraViewAABB")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetCameraViewAABB", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB =
            unsafe { cordl_method_info.invoke_unchecked((), (camera))? };
        Ok(__cordl_ret.into())
    }
    pub fn InitializeRendering() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "InitializeRendering",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "InitializeRendering",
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
    pub fn IsCameraTypeValid(
        camera: quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>),
                            (),
                            bool,
                            1usize,
                        >("IsCameraTypeValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsCameraTypeValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (camera))? };
        Ok(__cordl_ret.into())
    }
    pub fn SRP_RenderAllWorlds(
        context: crate::UnityEngine::Rendering::ScriptableRenderContext,
        cameras: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<
                quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::Rendering::ScriptableRenderContext,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    quest_hook::libil2cpp::Gc<crate::UnityEngine::Camera>,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SRP_RenderAllWorlds"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SRP_RenderAllWorlds",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (context, cameras))? };
        Ok(__cordl_ret.into())
    }
    pub fn SendDrawResultsToCommandBuffer(
        physicsWorld: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        drawResults: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        thickness: f32,
        fillAlpha: f32,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
                            f32,
                            f32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "SendDrawResultsToCommandBuffer",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SendDrawResultsToCommandBuffer",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    physicsWorld,
                    drawResults,
                    transformPlane,
                    thickness,
                    fillAlpha,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ShutdownRendering() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "ShutdownRendering",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ShutdownRendering",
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub m_Drawers: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<
                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
            >,
        >,
    >,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer/DrawerGroup",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
    pub type BaseDrawer =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
    )]
    pub type CapsuleGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
    )]
    pub type CircleGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
    pub type LineDrawer =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
    pub type PointDrawer =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
    )]
    pub type PolygonGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer;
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
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
                            >,
                            f32,
                            f32,
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 6usize>("Draw")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Draw",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
    pub fn get_isValid(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("get_isValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_isValid",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl AsRef<crate::System::IDisposable>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
impl AsMut<crate::System::IDisposable>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub m_Disposed: bool,
    pub m_Mesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
    pub m_GraphicsBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::GraphicsBuffer>,
    pub m_CommandData: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            crate::UnityEngine::GraphicsBuffer_IndirectDrawIndexedArgs,
        >,
    >,
    pub m_ElementBuffer: quest_hook::libil2cpp::Gc<crate::UnityEngine::ComputeBuffer>,
    pub m_ShaderMaterial: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>,
    pub m_ShaderMaterialPropertyBlock:
        quest_hook::libil2cpp::Gc<crate::UnityEngine::MaterialPropertyBlock>,
    pub m_CullingBounds: crate::UnityEngine::Bounds,
    pub m_ElementBufferShaderProperty: i32,
    pub m_TransformPlaneShaderProperty: i32,
    pub m_ThicknessShaderProperty: i32,
    pub m_FillAlphaShaderProperty: i32,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/BaseDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer/DrawerGroup/BaseDrawer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/BaseDrawer"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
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
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetMesh(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
                            0usize,
                        >("GetMesh")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetMesh", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
impl AsRef<crate::System::IDisposable>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
impl AsMut<crate::System::IDisposable>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    __cordl_parent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/CapsuleGeometryDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsWorldRenderer/DrawerGroup/CapsuleGeometryDrawer",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsWorldRenderer/DrawerGroup/CapsuleGeometryDrawer"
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
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
impl std::ops::Deref
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    type Target = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
impl std::ops::DerefMut
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer {
    __cordl_parent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/CircleGeometryDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer/DrawerGroup/CircleGeometryDrawer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D",
                    "PhysicsWorldRenderer/DrawerGroup/CircleGeometryDrawer"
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
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer
{
    type Target =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer {
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_LineDrawer {
    __cordl_parent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/LineDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer/DrawerGroup/LineDrawer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/LineDrawer"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer
{
    type Target =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer {
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_PointDrawer {
    __cordl_parent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/PointDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorldRenderer/DrawerGroup/PointDrawer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/PointDrawer"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer
{
    type Target =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer {
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    __cordl_parent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorldRenderer/DrawerGroup/PolygonGeometryDrawer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsWorldRenderer/DrawerGroup/PolygonGeometryDrawer",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsWorldRenderer/DrawerGroup/PolygonGeometryDrawer"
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
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
impl std::ops::Deref
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    type Target = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
impl std::ops::DerefMut
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    pub fn Draw(
        &mut self,
        rendererCommandBuffer: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::Rendering::CommandBuffer,
        >,
        drawResults: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults,
        >,
        thickness: f32,
        fillAlpha: f32,
        transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
        drawCapacity: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 5u16, "Draw"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    rendererCommandBuffer,
                    drawResults,
                    thickness,
                    fillAlpha,
                    transformPlane,
                    drawCapacity,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
