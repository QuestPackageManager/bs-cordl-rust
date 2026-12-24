use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorGroupParent")]
cordl_type! {
    #[il2cpp("", "LightColorGroupParent", feature = "LightColorGroupParent")]
    class LightColorGroupParent: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEditTimeValidated,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
