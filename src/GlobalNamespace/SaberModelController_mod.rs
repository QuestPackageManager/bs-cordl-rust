use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberModelController")]
cordl_type! {
    #[il2cpp("", "SaberModelController", feature = "SaberModelController")]
    class SaberModelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberTrail: __il::Gc<crate::GlobalNamespace::SaberTrail>,
            pub _setSaberGlowColors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SetSaberGlowColor>>>,
            pub _setSaberFakeGlowColors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SetSaberFakeGlowColor>>>,
            pub _saberLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
        }
        methods {
            inst fn Init(parent: __il::Gc<crate::UnityEngine::Transform>, saber: __il::Gc<crate::GlobalNamespace::Saber>, trailTintColor: crate::UnityEngine::Color, modelName: __il::Gc<__il::Il2CppString>);
            inst fn InitColor(saberType: crate::GlobalNamespace::SaberType);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
