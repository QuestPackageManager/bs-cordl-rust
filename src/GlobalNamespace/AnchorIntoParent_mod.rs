use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnchorIntoParent")]
cordl_type! {
    #[il2cpp("", "AnchorIntoParent", feature = "AnchorIntoParent")]
    class AnchorIntoParent: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _parentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _positionOffset: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
