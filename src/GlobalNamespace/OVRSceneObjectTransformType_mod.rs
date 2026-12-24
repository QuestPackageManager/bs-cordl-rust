use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneObjectTransformType")]
cordl_type! {
    #[il2cpp("", "OVRSceneObjectTransformType", feature = "OVRSceneObjectTransformType")]
    class OVRSceneObjectTransformType: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub TransformType: crate::GlobalNamespace::OVRSceneObjectTransformType_Transformation,
        }
        types {
            #[cfg(feature = "OVRSceneObjectTransformType+Transformation")]
            pub Transformation = crate::GlobalNamespace::OVRSceneObjectTransformType_Transformation;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneObjectTransformType+Transformation")]
cordl_type! {
    #[il2cpp("", "OVRSceneObjectTransformType/Transformation")]
    enum OVRSceneObjectTransformType_Transformation: i32 {
        None = 2i32,
        Plane = 1i32,
        Volume = 0i32,
    }
}
