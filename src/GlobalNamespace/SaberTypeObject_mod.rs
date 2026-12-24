use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberTypeObject")]
cordl_type! {
    #[il2cpp("", "SaberTypeObject", feature = "SaberTypeObject")]
    class SaberTypeObject: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberType: crate::GlobalNamespace::SaberType,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_saberType() -> crate::GlobalNamespace::SaberType;
        }
    }
}
