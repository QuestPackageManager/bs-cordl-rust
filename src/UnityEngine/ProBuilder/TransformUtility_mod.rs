use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+TransformUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "TransformUtility", feature = "UnityEngine+ProBuilder+TransformUtility")]
    class TransformUtility: __il::Il2CppObject {
        methods {
            static fn InverseTransformVertex(transform: __il::Gc<crate::UnityEngine::Transform>, vertex: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn ReparentChildren(t: __il::Gc<crate::UnityEngine::Transform>);
            static fn TransformVertex(transform: __il::Gc<crate::UnityEngine::Transform>, vertex: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn UnparentChildren(t: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
