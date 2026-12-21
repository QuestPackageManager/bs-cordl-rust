use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VertexPath")]
cordl_type! {
    #[il2cpp("", "VertexPath", feature = "VertexPath")]
    class VertexPath: __il::Il2CppObject {
        fields {
            pub vertexCount: i32,
            pub _localVertices: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::VertexPath_Vertex>>,
            pub _length: f32,
            pub _cumulativeLengthAtEachVertex: __il::Gc<__il::Il2CppArray<f32>>,
            pub _anchorVertexMap: __il::Gc<__il::Il2CppArray<i32>>,
        }
        types {
            #[cfg(feature = "VertexPath+Vertex")]
            pub Vertex = crate::GlobalNamespace::VertexPath_Vertex;
        }
        methods {
            inst fn AddVertex(p0: __il::ByRef<crate::UnityEngine::Vector3>, p1: __il::ByRef<crate::UnityEngine::Vector3>, p2: __il::ByRef<crate::UnityEngine::Vector3>, p3: __il::ByRef<crate::UnityEngine::Vector3>, t: f32, lastRotationAxis: __il::ByRefMut<crate::UnityEngine::Vector3>, currentPathLength: __il::ByRefMut<f32>, lastVertex: __il::ByRefMut<crate::GlobalNamespace::VertexPath_Vertex>, vertCount: __il::ByRefMut<i32>);
            inst fn GetPoint(index: i32) -> crate::UnityEngine::Vector3;
            inst fn GetVertex(index: i32, position: __il::ByRefMut<crate::UnityEngine::Vector3>, tangent: __il::ByRefMut<crate::UnityEngine::Vector3>, normal: __il::ByRefMut<crate::UnityEngine::Vector3>);
            ctor fn New(numberOfPathSegments: i32);
            inst fn SplitBezierPathIntoFixNumberOfSegments(bezierPath: __il::Gc<crate::GlobalNamespace::BezierPath>, numberOfVertexSegments: i32);
            inst fn TimeAtPoint(pointIndex: i32) -> f32;
            inst fn UpdateByBezierPath(bezierPath: __il::Gc<crate::GlobalNamespace::BezierPath>);
            inst fn _ctor(numberOfPathSegments: i32) = ".ctor";
            inst fn get_length() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_VertexPath+Vertex")]
cordl_type! {
    #[il2cpp("", "VertexPath/Vertex", feature = "VertexPath+Vertex")]
    struct VertexPath_Vertex {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub tangent: crate::UnityEngine::Vector3,
            pub normal: crate::UnityEngine::Vector3,
        }
    }
}
