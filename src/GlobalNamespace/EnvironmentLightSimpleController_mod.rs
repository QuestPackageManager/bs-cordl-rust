use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentLightSimpleController")]
cordl_type! {
    #[il2cpp("", "EnvironmentLightSimpleController", feature = "EnvironmentLightSimpleController")]
    class EnvironmentLightSimpleController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _color: crate::UnityEngine::Color,
            pub _colorId: i32,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
