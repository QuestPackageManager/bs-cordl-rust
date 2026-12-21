use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+MeshInfoBindings")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "MeshInfoBindings", feature = "UnityEngine+TextCore+Text+MeshInfoBindings")]
    struct MeshInfoBindings {
        fields {
            pub vertexData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextCoreVertex>>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub vertexCount: i32,
        }
    }
}
