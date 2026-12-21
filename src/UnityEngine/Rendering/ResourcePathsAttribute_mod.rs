use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ResourcePathsAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ResourcePathsAttribute", feature = "UnityEngine+Rendering+ResourcePathsAttribute")]
    class ResourcePathsAttribute: crate::UnityEngine::Rendering::ResourcePathsBaseAttribute {
        methods {
            ctor fn New(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, location: crate::UnityEngine::Rendering::SearchType);
            inst fn _ctor(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, location: crate::UnityEngine::Rendering::SearchType) = ".ctor";
        }
    }
}
