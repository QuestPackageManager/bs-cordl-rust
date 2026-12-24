use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomBoundingBox")]
cordl_type! {
    #[il2cpp("", "CustomBoundingBox", feature = "CustomBoundingBox")]
    class CustomBoundingBox: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _boundingBoxCenter: crate::UnityEngine::Vector3,
            pub _boundingBoxSize: crate::UnityEngine::Vector3,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
