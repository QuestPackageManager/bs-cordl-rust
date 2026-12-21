use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderTargetHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderTargetHandle", feature = "UnityEngine+Rendering+Universal+RenderTargetHandle")]
    struct RenderTargetHandle {
        fields {
            pub _id_k__BackingField: i32,
            pub _rtid_k__BackingField: crate::UnityEngine::Rendering::RenderTargetIdentifier,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RenderTargetHandle0(other: crate::UnityEngine::Rendering::Universal::RenderTargetHandle) -> bool = "Equals";
            static fn GetCameraTarget(cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>) -> crate::UnityEngine::Rendering::Universal::RenderTargetHandle;
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasInternalRenderTargetId() -> bool;
            inst fn Identifier() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn Init_Il2CppString0(shaderProperty: __il::Gc<__il::Il2CppString>) = "Init";
            inst fn Init_RenderTargetIdentifier1(renderTargetIdentifier: crate::UnityEngine::Rendering::RenderTargetIdentifier) = "Init";
            inst fn _ctor_RTHandle1(rtHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = ".ctor";
            inst fn _ctor_RenderTargetIdentifier0(renderTargetIdentifier: crate::UnityEngine::Rendering::RenderTargetIdentifier) = ".ctor";
            inst fn get_id() -> i32;
            inst fn get_rtid() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            static fn op_Equality(c1: crate::UnityEngine::Rendering::Universal::RenderTargetHandle, c2: crate::UnityEngine::Rendering::Universal::RenderTargetHandle) -> bool;
            static fn op_Inequality(c1: crate::UnityEngine::Rendering::Universal::RenderTargetHandle, c2: crate::UnityEngine::Rendering::Universal::RenderTargetHandle) -> bool;
            inst fn set_id(value: i32);
            inst fn set_rtid(value: crate::UnityEngine::Rendering::RenderTargetIdentifier);
        }
    }
}
