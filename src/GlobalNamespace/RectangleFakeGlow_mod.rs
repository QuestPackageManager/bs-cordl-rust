use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RectangleFakeGlow")]
cordl_type! {
    #[il2cpp("", "RectangleFakeGlow", feature = "RectangleFakeGlow")]
    class RectangleFakeGlow: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _size: crate::UnityEngine::Vector2,
            pub _edgeSize: f32,
            pub _color: crate::UnityEngine::Color,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
