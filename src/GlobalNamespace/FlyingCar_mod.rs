use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingCar")]
cordl_type! {
    #[il2cpp("", "FlyingCar", feature = "FlyingCar")]
    class FlyingCar: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _startZ: f32,
            pub _endZ: f32,
            pub _speed: f32,
            pub _progress: f32,
            pub _pos: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdatePos();
            inst fn _ctor() = ".ctor";
        }
    }
}
