use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupElementsSpawner")]
cordl_type! {
    #[il2cpp("", "LightGroupElementsSpawner", feature = "LightGroupElementsSpawner")]
    class LightGroupElementsSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _useAlternatePrefab: bool,
            pub _alternateLightPrefab: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
