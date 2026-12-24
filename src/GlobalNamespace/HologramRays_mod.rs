use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HologramRays")]
cordl_type! {
    #[il2cpp("", "HologramRays", feature = "HologramRays")]
    class HologramRays: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _raysMeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _targetTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _laserHolderTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hologramRaysTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hologramRaysMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _topYPosition: f32,
            pub _bottomYPosition: f32,
            pub cachedExtent: f32,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _transitionTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _bloomColor: crate::UnityEngine::Color,
            pub _bloomTransparentColor: crate::UnityEngine::Color,
            pub _alpha: f32,
            pub _raysDistance: f32,
            pub _raysLocalScale: crate::UnityEngine::Vector3,
            pub boundsInitialized: bool,
        }
        methods {
            inst fn Animate(turningOn: bool, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn Awake();
            inst fn FadingCoroutine(turningOn: bool, duration: f32, easeType: crate::GlobalNamespace::EaseType) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnValidate();
            inst fn Refresh();
            static fn RuntimeInit();
            inst fn Update();
            inst fn UpdateBounds();
            inst fn _Awake_b__22_0(f: f32) = "<Awake>b__22_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
