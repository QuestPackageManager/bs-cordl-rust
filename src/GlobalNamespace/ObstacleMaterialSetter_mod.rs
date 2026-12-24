use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleMaterialSetter")]
cordl_type! {
    #[il2cpp("", "ObstacleMaterialSetter", feature = "ObstacleMaterialSetter")]
    class ObstacleMaterialSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lwCoreMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _hwCoreMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _texturedCoreMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _fakeGlowLWMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _fakeGlowTexturedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _obstacleCoreRenderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _obstacleFakeGlowRenderer: __il::Gc<crate::UnityEngine::Renderer>,
        }
        methods {
            inst fn Init(obstacleQuality: crate::BeatSaber::Settings::QualitySettings_ObstacleQuality, screenDisplacementEffects: bool);
            ctor fn New();
            inst fn SetCoreMaterial(renderer: __il::Gc<crate::UnityEngine::Renderer>, obstacleQuality: crate::BeatSaber::Settings::QualitySettings_ObstacleQuality, screenDisplacementEffects: bool);
            inst fn SetFakeGlowMaterial(renderer: __il::Gc<crate::UnityEngine::Renderer>, obstacleQuality: crate::BeatSaber::Settings::QualitySettings_ObstacleQuality);
            inst fn _ctor() = ".ctor";
        }
    }
}
