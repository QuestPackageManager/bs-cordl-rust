use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomValueToShader")]
cordl_type! {
    #[il2cpp("", "RandomValueToShader", feature = "RandomValueToShader")]
    class RandomValueToShader: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _lastFrameNum: i32,
        }
        methods {
            ctor fn New();
            inst fn SetRandom(random: __il::Gc<crate::GlobalNamespace::IRandom>);
            inst fn SetRandomValueToShaders();
            inst fn _ctor() = ".ctor";
        }
    }
}
