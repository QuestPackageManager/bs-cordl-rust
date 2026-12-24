use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderMeshConstructorCrossedStrips")]
cordl_type! {
    #[il2cpp("", "SliderMeshConstructorCrossedStrips", feature = "SliderMeshConstructorCrossedStrips")]
    class SliderMeshConstructorCrossedStrips: crate::GlobalNamespace::SliderMeshConstructor, marker = UnityObject {
        fields {
            pub _triangleMap: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            virtual(4) fn CreateSliderMeshInternal(path: __il::Gc<crate::GlobalNamespace::VertexPath>, zDistanceBetweenNotes: f32, bounds: __il::ByRefMut<crate::UnityEngine::Bounds>);
            virtual(6) fn GetTrianglesCount(path: __il::Gc<crate::GlobalNamespace::VertexPath>) -> i32;
            virtual(5) fn GetVertexCount(path: __il::Gc<crate::GlobalNamespace::VertexPath>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
