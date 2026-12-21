use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeSamplingDebugData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeSamplingDebugData", feature = "UnityEngine+Rendering+ProbeSamplingDebugData")]
    class ProbeSamplingDebugData: __il::Il2CppObject {
        fields {
            pub update: crate::UnityEngine::Rendering::ProbeSamplingDebugUpdate,
            pub coordinates: crate::UnityEngine::Vector2,
            pub forceScreenCenterCoordinates: bool,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub shortcutPressed: bool,
            pub positionNormalBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
