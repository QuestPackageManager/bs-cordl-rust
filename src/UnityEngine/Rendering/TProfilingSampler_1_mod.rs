use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TProfilingSampler_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TProfilingSampler`1", feature = "UnityEngine+Rendering+TProfilingSampler_1")]
    class TProfilingSampler_1<TEnum>: crate::UnityEngine::Rendering::ProfilingSampler {
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
