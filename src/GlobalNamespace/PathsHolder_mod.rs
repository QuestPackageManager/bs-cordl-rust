use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PathsHolder")]
cordl_type! {
    #[il2cpp("", "PathsHolder", feature = "PathsHolder")]
    class PathsHolder: __il::Il2CppObject {
        fields {
            pub _bezierPath: __il::Gc<crate::GlobalNamespace::BezierPath>,
            pub _vertexPath: __il::Gc<crate::GlobalNamespace::VertexPath>,
        }
        methods {
            ctor fn New(numberOfFixedVertexPathSegments: i32, updateVertexPath: bool);
            inst fn UpdateVertexPathByBezierPath();
            inst fn _ctor(numberOfFixedVertexPathSegments: i32, updateVertexPath: bool) = ".ctor";
            inst fn get_bezierPath() -> __il::Gc<crate::GlobalNamespace::BezierPath>;
            inst fn get_vertexPath() -> __il::Gc<crate::GlobalNamespace::VertexPath>;
        }
    }
}
