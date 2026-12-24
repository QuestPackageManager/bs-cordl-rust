use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRayTransformer")]
cordl_type! {
    #[il2cpp("", "OVRRayTransformer", feature = "OVRRayTransformer")]
    class OVRRayTransformer: crate::UnityEngine::MonoBehaviour, contract = OVRRayTransformer_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            abstract(4) fn TransformRay(ray: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray;
            inst fn _ctor() = ".ctor";
        }
    }
}
