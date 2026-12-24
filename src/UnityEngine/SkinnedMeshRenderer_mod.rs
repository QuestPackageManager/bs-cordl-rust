use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SkinnedMeshRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "SkinnedMeshRenderer", feature = "UnityEngine+SkinnedMeshRenderer")]
    class SkinnedMeshRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        methods {
            static fn BakeMesh_Injected(_unity_self: crate::System::IntPtr, mesh: crate::System::IntPtr, useScale: bool);
            inst fn BakeMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::Mesh>) = "BakeMesh";
            inst fn BakeMesh__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::Mesh>, useScale: bool) = "BakeMesh";
            inst fn GetBlendShapeWeight(index: i32) -> f32;
            static fn GetBlendShapeWeight_Injected(_unity_self: crate::System::IntPtr, index: i32) -> f32;
            inst fn GetPreviousVertexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn GetPreviousVertexBufferImpl() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn GetPreviousVertexBufferImpl_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetShaderUserValue() -> u32;
            inst fn GetVertexBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn GetVertexBufferImpl() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn GetVertexBufferImpl_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn Internal_GetShaderUserValueUInt() -> u32;
            static fn Internal_GetShaderUserValueUInt_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn Internal_SetShaderUserValueUInt(v: u32);
            static fn Internal_SetShaderUserValueUInt_Injected(_unity_self: crate::System::IntPtr, v: u32);
            ctor fn New();
            inst fn SetBlendShapeWeight(index: i32, value: f32);
            static fn SetBlendShapeWeight_Injected(_unity_self: crate::System::IntPtr, index: i32, value: f32);
            inst fn SetShaderUserValue(v: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_bones() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            static fn get_bones_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_forceMatrixRecalculationPerRender() -> bool;
            static fn get_forceMatrixRecalculationPerRender_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_quality() -> crate::UnityEngine::SkinQuality;
            static fn get_quality_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SkinQuality;
            inst fn get_rootBone() -> __il::Gc<crate::UnityEngine::Transform>;
            static fn get_rootBone_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_sharedMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_sharedMesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_skinnedMotionVectors() -> bool;
            static fn get_skinnedMotionVectors_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_updateWhenOffscreen() -> bool;
            static fn get_updateWhenOffscreen_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_vertexBufferTarget() -> crate::UnityEngine::GraphicsBuffer_Target;
            static fn get_vertexBufferTarget_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::GraphicsBuffer_Target;
            inst fn set_bones(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>);
            static fn set_bones_Injected(_unity_self: crate::System::IntPtr, value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>);
            inst fn set_forceMatrixRecalculationPerRender(value: bool);
            static fn set_forceMatrixRecalculationPerRender_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_quality(value: crate::UnityEngine::SkinQuality);
            static fn set_quality_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SkinQuality);
            inst fn set_rootBone(value: __il::Gc<crate::UnityEngine::Transform>);
            static fn set_rootBone_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_sharedMesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_sharedMesh_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_skinnedMotionVectors(value: bool);
            static fn set_skinnedMotionVectors_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_updateWhenOffscreen(value: bool);
            static fn set_updateWhenOffscreen_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_vertexBufferTarget(value: crate::UnityEngine::GraphicsBuffer_Target);
            static fn set_vertexBufferTarget_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::GraphicsBuffer_Target);
        }
    }
}
