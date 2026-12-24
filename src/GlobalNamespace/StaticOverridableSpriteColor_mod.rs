use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticOverridableSpriteColor")]
cordl_type! {
    #[il2cpp("", "StaticOverridableSpriteColor", feature = "StaticOverridableSpriteColor")]
    class StaticOverridableSpriteColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _colorType: crate::GlobalNamespace::ColorType,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
        }
        methods {
            ctor fn New();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
