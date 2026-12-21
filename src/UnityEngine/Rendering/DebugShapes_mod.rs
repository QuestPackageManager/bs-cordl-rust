use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugShapes")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugShapes", feature = "UnityEngine+Rendering+DebugShapes")]
    class DebugShapes: __il::Il2CppObject {
        fields {
            pub m_sphereMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_boxMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_coneMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_pyramidMesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            inst fn BuildBox(outputMesh: __il::ByRefMut<__il::Gc<crate::UnityEngine::Mesh>>, length: f32, width: f32, height: f32);
            inst fn BuildCone(outputMesh: __il::ByRefMut<__il::Gc<crate::UnityEngine::Mesh>>, height: f32, topRadius: f32, bottomRadius: f32, nbSides: i32);
            inst fn BuildCustomSphereMesh(radius: f32, longSubdiv: u32, latSubdiv: u32) -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn BuildPyramid(outputMesh: __il::ByRefMut<__il::Gc<crate::UnityEngine::Mesh>>, width: f32, height: f32, depth: f32);
            inst fn BuildShapes();
            inst fn BuildSphere(outputMesh: __il::ByRefMut<__il::Gc<crate::UnityEngine::Mesh>>, radius: f32, longSubdiv: u32, latSubdiv: u32);
            ctor fn New();
            inst fn RebuildResources();
            inst fn RequestBoxMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn RequestConeMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn RequestPyramidMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn RequestSphereMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::DebugShapes>;
        }
    }
}
