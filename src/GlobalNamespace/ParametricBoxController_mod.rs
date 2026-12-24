use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParametricBoxController")]
cordl_type! {
    #[il2cpp("", "ParametricBoxController", feature = "ParametricBoxController")]
    class ParametricBoxController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub width: f32,
            pub height: f32,
            pub length: f32,
            pub heightCenter: f32,
            pub color: crate::UnityEngine::Color,
            pub alphaMultiplier: f32,
            pub minAlpha: f32,
            pub alphaStart: f32,
            pub alphaEnd: f32,
            pub widthStart: f32,
            pub widthEnd: f32,
            pub _useCollision_k__BackingField: bool,
            pub _collisionHeight_k__BackingField: f32,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn get_collisionHeight() -> f32;
            inst fn get_useCollision() -> bool;
            inst fn set_collisionHeight(value: f32);
            inst fn set_useCollision(value: bool);
        }
    }
}
