use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingResults")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingResults", feature = "UnityEngine+Rendering+CullingResults")]
    struct CullingResults {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::CullingResults>,
        }
        fields {
            pub ptr: crate::System::IntPtr,
            pub m_AllocationInfo: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn ComputeDirectionalShadowMatricesAndCullingPrimitives_Injected(cullingResultsPtr: crate::System::IntPtr, activeLightIndex: i32, splitIndex: i32, splitCount: i32, splitRatio: __il::ByRef<crate::UnityEngine::Vector3>, shadowResolution: i32, shadowNearPlaneOffset: f32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool;
            static fn ComputeDirectionalShadowMatricesAndCullingPrimitives_IntPtr_i32_Vector3_i32_f32_ByRefMut0(cullingResultsPtr: crate::System::IntPtr, activeLightIndex: i32, splitIndex: i32, splitCount: i32, splitRatio: crate::UnityEngine::Vector3, shadowResolution: i32, shadowNearPlaneOffset: f32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputeDirectionalShadowMatricesAndCullingPrimitives";
            inst fn ComputeDirectionalShadowMatricesAndCullingPrimitives_i32_Vector3_i32_f32_ByRefMut1(activeLightIndex: i32, splitIndex: i32, splitCount: i32, splitRatio: crate::UnityEngine::Vector3, shadowResolution: i32, shadowNearPlaneOffset: f32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputeDirectionalShadowMatricesAndCullingPrimitives";
            static fn ComputePointShadowMatricesAndCullingPrimitives_IntPtr_i32_CubemapFace_f32_ByRefMut0(cullingResultsPtr: crate::System::IntPtr, activeLightIndex: i32, cubemapFace: crate::UnityEngine::CubemapFace, fovBias: f32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputePointShadowMatricesAndCullingPrimitives";
            inst fn ComputePointShadowMatricesAndCullingPrimitives_i32_CubemapFace_f32_ByRefMut1(activeLightIndex: i32, cubemapFace: crate::UnityEngine::CubemapFace, fovBias: f32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputePointShadowMatricesAndCullingPrimitives";
            static fn ComputeSpotShadowMatricesAndCullingPrimitives_IntPtr_i32_ByRefMut0(cullingResultsPtr: crate::System::IntPtr, activeLightIndex: i32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputeSpotShadowMatricesAndCullingPrimitives";
            inst fn ComputeSpotShadowMatricesAndCullingPrimitives_i32_ByRefMut1(activeLightIndex: i32, viewMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, projMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, shadowSplitData: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowSplitData>) -> bool = "ComputeSpotShadowMatricesAndCullingPrimitives";
            inst fn Equals_CullingResults0(other: crate::UnityEngine::Rendering::CullingResults) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn FillLightAndReflectionProbeIndices_ComputeBuffer1(computeBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "FillLightAndReflectionProbeIndices";
            static fn FillLightAndReflectionProbeIndices_Injected(cullingResultsPtr: crate::System::IntPtr, computeBuffer: crate::System::IntPtr);
            static fn FillLightAndReflectionProbeIndices_IntPtr_ComputeBuffer0(cullingResultsPtr: crate::System::IntPtr, computeBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "FillLightAndReflectionProbeIndices";
            static fn FillLightIndexMap(cullingResultsPtr: crate::System::IntPtr, indexMapPtr: crate::System::IntPtr, indexMapSize: i32);
            virtual(2) fn GetHashCode() -> i32;
            static fn GetLightIndexCount(cullingResultsPtr: crate::System::IntPtr) -> i32;
            inst fn GetLightIndexMap(allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<i32>;
            static fn GetLightIndexMapSize(cullingResultsPtr: crate::System::IntPtr) -> i32;
            inst fn GetNativeArray<T>(dataPointer: __il::Gc<__il::Il2CppObject>, length: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn GetReflectionProbeIndexCount(cullingResultsPtr: crate::System::IntPtr) -> i32;
            static fn GetShadowCasterBounds_IntPtr_i32_ByRefMut0(cullingResultsPtr: crate::System::IntPtr, lightIndex: i32, bounds: __il::ByRefMut<crate::UnityEngine::Bounds>) -> bool = "GetShadowCasterBounds";
            inst fn GetShadowCasterBounds_i32_ByRefMut1(lightIndex: i32, outBounds: __il::ByRefMut<crate::UnityEngine::Bounds>) -> bool = "GetShadowCasterBounds";
            static fn SetLightIndexMap_IntPtr_IntPtr_i32_0(cullingResultsPtr: crate::System::IntPtr, indexMapPtr: crate::System::IntPtr, indexMapSize: i32) = "SetLightIndexMap";
            inst fn SetLightIndexMap_NativeArray_1_1(lightIndexMap: crate::Unity::Collections::NativeArray_1<i32>) = "SetLightIndexMap";
            inst fn get_lightAndReflectionProbeIndexCount() -> i32;
            inst fn get_visibleLights() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>;
            inst fn get_visibleReflectionProbes() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleReflectionProbe>;
            static fn op_Equality(left: crate::UnityEngine::Rendering::CullingResults, right: crate::UnityEngine::Rendering::CullingResults) -> bool;
        }
    }
}
