use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CuttingManager")]
cordl_type! {
    #[il2cpp("", "CuttingManager", feature = "CuttingManager")]
    class CuttingManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _noteCutter: __il::Gc<crate::GlobalNamespace::NoteCutter>,
        }
        methods {
            inst fn HandleSaberManagerDidUpdateSaberPositions(leftSaber: __il::Gc<crate::GlobalNamespace::Saber>, rightSaber: __il::Gc<crate::GlobalNamespace::Saber>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
