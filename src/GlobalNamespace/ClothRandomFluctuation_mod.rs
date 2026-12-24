use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ClothRandomFluctuation")]
cordl_type! {
    #[il2cpp("", "ClothRandomFluctuation", feature = "ClothRandomFluctuation")]
    class ClothRandomFluctuation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _cloth: __il::Gc<crate::UnityEngine::Cloth>,
            pub _useLocalExternalFluctuations: bool,
            pub _externalFluctuations: crate::UnityEngine::Vector3,
            pub _useLocalRandomFluctuations: bool,
            pub _minFluctuations: crate::UnityEngine::Vector3,
            pub _maxFluctuations: crate::UnityEngine::Vector3,
            pub _compoundSins: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ClothRandomFluctuation_SineLayer>>>,
            pub _speed: f32,
        }
        types {
            #[cfg(feature = "ClothRandomFluctuation+SineLayer")]
            pub SineLayer = crate::GlobalNamespace::ClothRandomFluctuation_SineLayer;
        }
        methods {
            inst fn FluctuateCloth(cloth: __il::Gc<crate::UnityEngine::Cloth>);
            inst fn GetNoise(_cordl_time: f32, offset: f32) -> f32;
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ClothRandomFluctuation+SineLayer")]
cordl_type! {
    #[il2cpp("", "ClothRandomFluctuation/SineLayer", feature = "ClothRandomFluctuation+SineLayer")]
    class ClothRandomFluctuation_SineLayer: __il::Il2CppObject {
        fields {
            pub multiplier: f32,
            pub offset: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
