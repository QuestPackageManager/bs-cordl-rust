use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParametricBoxFakeGlowController")]
cordl_type! {
    #[il2cpp("", "ParametricBoxFakeGlowController", feature = "ParametricBoxFakeGlowController")]
    class ParametricBoxFakeGlowController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub width: f32,
            pub height: f32,
            pub length: f32,
            pub edgeSize: f32,
            pub edgeSizeMultiplier: f32,
            pub color: crate::UnityEngine::Color,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn set_localPosition(value: crate::UnityEngine::Vector3);
        }
    }
}
