use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ResourcePathsBaseAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ResourcePathsBaseAttribute", feature = "UnityEngine+Rendering+ResourcePathsBaseAttribute")]
    class ResourcePathsBaseAttribute: crate::System::Attribute, contract = ResourcePathsBaseAttribute_Methods {
        methods {
            ctor fn New(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isField: bool, location: crate::UnityEngine::Rendering::SearchType);
            inst fn _ctor(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isField: bool, location: crate::UnityEngine::Rendering::SearchType) = ".ctor";
        }
    }
}
