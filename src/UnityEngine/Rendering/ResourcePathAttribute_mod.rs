use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ResourcePathAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ResourcePathAttribute", feature = "UnityEngine+Rendering+ResourcePathAttribute")]
    class ResourcePathAttribute: crate::UnityEngine::Rendering::ResourcePathsBaseAttribute {
        methods {
            ctor fn New(path: __il::Gc<__il::Il2CppString>, location: crate::UnityEngine::Rendering::SearchType);
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, location: crate::UnityEngine::Rendering::SearchType) = ".ctor";
        }
    }
}
