use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuNeonLightsGenerator")]
cordl_type! {
    #[il2cpp("", "MenuNeonLightsGenerator", feature = "MenuNeonLightsGenerator")]
    class MenuNeonLightsGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _generate: bool,
            pub _radius: f32,
            pub _angle: f32,
            pub _numberOfElements: i32,
            pub _intensityCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _intensityMultiplier: f32,
            pub _lengthCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _lengthMultiplier: f32,
            pub _widthCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _widthMultiplier: f32,
            pub _neonLightPrefab: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _afterSpawnRotation: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
