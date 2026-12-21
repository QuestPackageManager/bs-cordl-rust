use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupRenderingUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupRenderingUtils", feature = "UnityEngine+Rendering+LODGroupRenderingUtils")]
    class LODGroupRenderingUtils: __il::Il2CppObject {
        methods {
            static fn CalculateFOVHalfAngle(fieldOfView: f32) -> f32;
            static fn CalculateLODDistance(relativeScreenHeight: f32, _cordl_size: f32) -> f32;
            static fn CalculatePerspectiveDistance(objPosition: crate::UnityEngine::Vector3, camPosition: crate::UnityEngine::Vector3, sqrScreenRelativeMetric: f32) -> f32;
            static fn CalculateScreenRelativeMetric(lodParams: crate::UnityEngine::Rendering::LODParameters, lodBias: f32) -> f32;
            static fn CalculateSqrPerspectiveDistance(objPosition: crate::UnityEngine::Vector3, camPosition: crate::UnityEngine::Vector3, sqrScreenRelativeMetric: f32) -> f32;
            static fn GetWorldReferencePoint(lodGroup: __il::Gc<crate::UnityEngine::LODGroup>) -> crate::UnityEngine::Vector3;
            static fn GetWorldSpaceScale(lodGroup: __il::Gc<crate::UnityEngine::LODGroup>) -> f32;
            static fn GetWorldSpaceSize(lodGroup: __il::Gc<crate::UnityEngine::LODGroup>) -> f32;
        }
    }
}
