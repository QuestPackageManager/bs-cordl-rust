use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MaterialParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MaterialParameter", feature = "UnityEngine+Rendering+MaterialParameter")]
    class MaterialParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Material>> {
        methods {
            ctor fn New(value: __il::Gc<crate::UnityEngine::Material>, overrideState: bool);
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::Material>, overrideState: bool) = ".ctor";
        }
    }
}
