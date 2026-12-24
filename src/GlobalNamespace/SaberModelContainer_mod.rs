use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberModelContainer")]
cordl_type! {
    #[il2cpp("", "SaberModelContainer", feature = "SaberModelContainer")]
    class SaberModelContainer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _saberModelControllerPrefab: __il::Gc<crate::GlobalNamespace::SaberModelController>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _initData: __il::Gc<crate::GlobalNamespace::SaberModelContainer_InitData>,
        }
        types {
            #[cfg(feature = "SaberModelContainer+InitData")]
            pub InitData = crate::GlobalNamespace::SaberModelContainer_InitData;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_saber() -> __il::Gc<crate::GlobalNamespace::Saber>;
        }
    }
}
#[cfg(feature = "cordl_class_SaberModelContainer+InitData")]
cordl_type! {
    #[il2cpp("", "SaberModelContainer/InitData", feature = "SaberModelContainer+InitData")]
    class SaberModelContainer_InitData: __il::Il2CppObject {
        fields {
            pub trailTintColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Color1(trailTintColor: crate::UnityEngine::Color);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Color1(trailTintColor: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
