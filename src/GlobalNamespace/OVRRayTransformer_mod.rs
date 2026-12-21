use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRayTransformer")]
cordl_type! {
    #[il2cpp("", "OVRRayTransformer", feature = "OVRRayTransformer")]
    class OVRRayTransformer: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            virtual(4) fn TransformRay(ray: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray;
            inst fn _ctor() = ".ctor";
        }
    }
}
