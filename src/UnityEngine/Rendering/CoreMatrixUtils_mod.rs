use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreMatrixUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreMatrixUtils", feature = "UnityEngine+Rendering+CoreMatrixUtils")]
    class CoreMatrixUtils: __il::Il2CppObject {
        methods {
            static fn MatrixTimesTranslation(inOutMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, translation: crate::UnityEngine::Vector3);
            static fn MultiplyGenericOrthoMatrix(ortho: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            static fn MultiplyOrthoMatrix(ortho: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4, centered: bool) -> crate::UnityEngine::Matrix4x4;
            static fn MultiplyOrthoMatrixCentered(ortho: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            static fn MultiplyPerspectiveMatrix(perspective: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            static fn MultiplyProjectionMatrix(projMatrix: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4, orthoCentered: bool) -> crate::UnityEngine::Matrix4x4;
            static fn TranslationTimesMatrix(inOutMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, translation: crate::UnityEngine::Vector3);
        }
    }
}
