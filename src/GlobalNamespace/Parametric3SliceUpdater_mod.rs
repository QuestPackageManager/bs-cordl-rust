use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Parametric3SliceUpdater")]
cordl_type! {
    #[il2cpp("", "Parametric3SliceUpdater", feature = "Parametric3SliceUpdater")]
    class Parametric3SliceUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _parametric3SliceSpriteController: __il::Gc<crate::GlobalNamespace::Parametric3SliceSpriteController>,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
