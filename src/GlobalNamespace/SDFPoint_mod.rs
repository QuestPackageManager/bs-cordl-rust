use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SDFPoint")]
cordl_type! {
    #[il2cpp("", "SDFPoint", feature = "SDFPoint")]
    class SDFPoint: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _radius: f32,
            pub _sqrtRadius: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_sqrtRadius() -> f32;
            inst fn set_sqrtRadius(value: f32);
        }
    }
}
