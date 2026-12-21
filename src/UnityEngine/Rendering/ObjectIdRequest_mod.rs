use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObjectIdRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObjectIdRequest", feature = "UnityEngine+Rendering+ObjectIdRequest")]
    class ObjectIdRequest: __il::Il2CppObject {
        fields {
            pub _destination_k__BackingField: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        methods {
            inst fn get_destination() -> __il::Gc<crate::UnityEngine::RenderTexture>;
        }
    }
}
