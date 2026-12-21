use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ResourceFormattedPathsAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ResourceFormattedPathsAttribute", feature = "UnityEngine+Rendering+ResourceFormattedPathsAttribute")]
    class ResourceFormattedPathsAttribute: crate::UnityEngine::Rendering::ResourcePathsBaseAttribute {
        methods {
            ctor fn New(pathFormat: __il::Gc<__il::Il2CppString>, rangeMin: i32, rangeMax: i32, location: crate::UnityEngine::Rendering::SearchType);
            inst fn _ctor(pathFormat: __il::Gc<__il::Il2CppString>, rangeMin: i32, rangeMax: i32, location: crate::UnityEngine::Rendering::SearchType) = ".ctor";
        }
    }
}
