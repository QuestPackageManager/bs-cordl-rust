use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatLine")]
cordl_type! {
    #[il2cpp("", "BeatLine", feature = "BeatLine")]
    class BeatLine: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _tubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _arriveFadeCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _jumpFadeCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _alphaMul: f32,
            pub _maxAlpha: f32,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>,
            pub _highlightTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _color: crate::UnityEngine::Color,
            pub _rotation: f32,
        }
        types {
            #[cfg(feature = "BeatLine+Pool")]
            pub Pool = crate::GlobalNamespace::BeatLine_Pool;
        }
        methods {
            inst fn AddHighlight(noteTime: f32);
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            inst fn Init(position: crate::UnityEngine::Vector3, rotation: f32);
            inst fn ManualUpdate(songTime: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isFinished() -> bool;
            inst fn get_rotation() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatLine+Pool")]
cordl_type! {
    #[il2cpp("", "BeatLine/Pool", feature = "BeatLine+Pool")]
    class BeatLine_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::BeatLine>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
