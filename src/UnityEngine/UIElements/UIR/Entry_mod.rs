use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Entry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Entry", feature = "UnityEngine+UIElements+UIR+Entry")]
    class Entry: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::EntryType,
            pub flags: crate::UnityEngine::UIElements::UIR::EntryFlags,
            pub vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub indices: crate::Unity::Collections::NativeSlice_1<u16>,
            pub texture: __il::Gc<crate::UnityEngine::Texture>,
            pub textScale: f32,
            pub fontSharpness: f32,
            pub gradientsOwner: __il::Gc<crate::UnityEngine::UIElements::VectorImage>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub immediateCallback: __il::Gc<crate::System::Action>,
            pub textureId: crate::UnityEngine::UIElements::TextureId,
            pub nextSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
            pub firstChild: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
            pub lastChild: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
