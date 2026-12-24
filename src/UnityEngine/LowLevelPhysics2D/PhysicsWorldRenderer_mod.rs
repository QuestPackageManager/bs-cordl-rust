use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer")]
    class PhysicsWorldRenderer: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
            pub DrawerGroup = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup;
        }
        methods {
            static fn BIRP_RenderAllWorlds(camera: __il::Gc<crate::UnityEngine::Camera>);
            static fn GetCameraViewAABB(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB;
            static fn InitializeRendering();
            static fn IsCameraTypeValid(camera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            static fn SRP_RenderAllWorlds(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            static fn SendDrawResultsToCommandBuffer(physicsWorld: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, drawResults: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, thickness: f32, fillAlpha: f32, drawCapacity: i32);
            static fn ShutdownRendering();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup")]
    class PhysicsWorldRenderer_DrawerGroup: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Drawers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
            pub BaseDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer")]
            pub CapsuleGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer")]
            pub CircleGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
            pub LineDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_LineDrawer;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
            pub PointDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PointDrawer;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer")]
            pub PolygonGeometryDrawer = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer;
        }
        methods {
            inst fn Dispose();
            inst fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isValid() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/BaseDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+BaseDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_BaseDrawer: __il::Il2CppObject, contract = PhysicsWorldRenderer_DrawerGroup_BaseDrawer_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Disposed: bool,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_GraphicsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_CommandData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GraphicsBuffer_IndirectDrawIndexedArgs>>,
            pub m_ElementBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_ShaderMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ShaderMaterialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub m_CullingBounds: crate::UnityEngine::Bounds,
            pub m_ElementBufferShaderProperty: i32,
            pub m_TransformPlaneShaderProperty: i32,
            pub m_ThicknessShaderProperty: i32,
            pub m_FillAlphaShaderProperty: i32,
        }
        methods {
            inst fn Dispose();
            abstract(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            inst fn GetMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/CapsuleGeometryDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CapsuleGeometryDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_CapsuleGeometryDrawer: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
        methods {
            virtual(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/CircleGeometryDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+CircleGeometryDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_CircleGeometryDrawer: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
        methods {
            virtual(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/LineDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+LineDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_LineDrawer: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
        methods {
            virtual(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/PointDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PointDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_PointDrawer: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
        methods {
            virtual(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldRenderer/DrawerGroup/PolygonGeometryDrawer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldRenderer+DrawerGroup+PolygonGeometryDrawer")]
    class PhysicsWorldRenderer_DrawerGroup_PolygonGeometryDrawer: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldRenderer_DrawerGroup_BaseDrawer {
        methods {
            virtual(5) fn Draw(rendererCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, drawResults: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults>, thickness: f32, fillAlpha: f32, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, drawCapacity: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
