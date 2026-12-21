use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DroneHover")]
cordl_type! {
    #[il2cpp("", "DroneHover", feature = "DroneHover")]
    class DroneHover: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _hoverAreaPerAxis: crate::UnityEngine::Vector3,
            pub _speed: f32,
            pub _compoundSins: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DroneHover_SineLayer>>>,
            pub _tiltTransforms: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _maxTiltAmount: f32,
            pub _tiltSpeed: f32,
            pub _tiltAheadOfTime: f32,
            pub _tiltToTarget: bool,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _cloth: __il::Gc<crate::UnityEngine::Cloth>,
        }
        types {
            #[cfg(feature = "DroneHover+SineLayer")]
            pub SineLayer = crate::GlobalNamespace::DroneHover_SineLayer;
        }
        methods {
            inst fn GetNoise(_cordl_time: f32, offset: f32) -> f32;
            inst fn GetNoiseVec3(_cordl_time: f32) -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateTiltTransform();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_DroneHover+SineLayer")]
cordl_type! {
    #[il2cpp("", "DroneHover/SineLayer", feature = "DroneHover+SineLayer")]
    class DroneHover_SineLayer: __il::Il2CppObject {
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
