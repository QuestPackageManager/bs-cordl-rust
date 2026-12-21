use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TransformDispatchData")]
cordl_type! {
    #[il2cpp("UnityEngine", "TransformDispatchData", feature = "UnityEngine+TransformDispatchData")]
    struct TransformDispatchData {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub transformedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub parentID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>,
            pub positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub rotations: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Quaternion>,
            pub scales: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
