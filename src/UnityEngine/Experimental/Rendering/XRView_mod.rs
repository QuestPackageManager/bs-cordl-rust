use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRView")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRView", feature = "UnityEngine+Experimental+Rendering+XRView")]
    struct XRView {
        fields {
            pub projMatrix: crate::UnityEngine::Matrix4x4,
            pub viewMatrix: crate::UnityEngine::Matrix4x4,
            pub prevViewMatrix: crate::UnityEngine::Matrix4x4,
            pub viewport: crate::UnityEngine::Rect,
            pub occlusionMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub visibleMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub textureArraySlice: i32,
            pub eyeCenterUV: crate::UnityEngine::Vector2,
            pub isPrevViewMatrixValid: bool,
        }
        methods {
            static fn ComputeEyeCenterUV(proj: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Vector2;
            inst fn _ctor(projMatrix: crate::UnityEngine::Matrix4x4, viewMatrix: crate::UnityEngine::Matrix4x4, prevViewMatrix: crate::UnityEngine::Matrix4x4, isPrevViewMatrixValid: bool, viewport: crate::UnityEngine::Rect, occlusionMesh: __il::Gc<crate::UnityEngine::Mesh>, visibleMesh: __il::Gc<crate::UnityEngine::Mesh>, textureArraySlice: i32) = ".ctor";
        }
    }
}
