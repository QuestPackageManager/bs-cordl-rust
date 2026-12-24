use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OneTimeLightColorEffect")]
cordl_type! {
    #[il2cpp("", "OneTimeLightColorEffect", feature = "OneTimeLightColorEffect")]
    class OneTimeLightColorEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _color: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _alpha: f32,
            pub _lightsId: i32,
            pub _lightWithIdManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
