use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+DrawParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "DrawParams", feature = "UnityEngine+UIElements+UIR+DrawParams")]
    class DrawParams: __il::Il2CppObject {
        fields {
            pub view: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Matrix4x4>>,
            pub scissor: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Rect>>,
            pub renderTexture: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub defaultMaterial: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
