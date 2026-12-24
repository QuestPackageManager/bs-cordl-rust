use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Parametric3SliceSpriteController")]
cordl_type! {
    #[il2cpp("", "Parametric3SliceSpriteController", feature = "Parametric3SliceSpriteController")]
    class Parametric3SliceSpriteController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _widthMultiplier: f32,
            pub width: f32,
            pub length: f32,
            pub center: f32,
            pub color: crate::UnityEngine::Color,
            pub alphaMultiplier: f32,
            pub minAlpha: f32,
            pub alphaStart: f32,
            pub alphaEnd: f32,
            pub widthStart: f32,
            pub widthEnd: f32,
            pub _useCollision_k__BackingField: bool,
            pub _collisionLength_k__BackingField: f32,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _isInitialized: bool,
        }
        consts {
            kMaxLength: f32 = 2500f32;
            kMaxWidth: f32 = 10f32;
        }
        methods {
            inst fn Awake();
            inst fn CreateMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_collisionLength() -> f32;
            inst fn get_useCollision() -> bool;
            inst fn set_collisionLength(value: f32);
            inst fn set_useCollision(value: bool);
        }
    }
}
