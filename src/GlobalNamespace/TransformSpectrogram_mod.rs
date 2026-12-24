use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TransformSpectrogram")]
cordl_type! {
    #[il2cpp("", "TransformSpectrogram", feature = "TransformSpectrogram")]
    class TransformSpectrogram: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _axis: crate::GlobalNamespace::LightAxis,
            pub _minPosition: f32,
            pub _maxPosition: f32,
            pub _scaleSamples: bool,
            pub _scale: f32,
            pub _spectrogramData: __il::Gc<crate::GlobalNamespace::BasicSpectrogramData>,
            pub _direction: crate::UnityEngine::Vector3,
            pub _defaultPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
