use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+DrawParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "DrawParams", feature = "UnityEngine+UIElements+UIR+DrawParams")]
    class DrawParams: __il::Il2CppObject {
        fields {
            pub view: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Matrix4x4>>,
            pub scissor: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Rect>>,
            pub defaultMaterial: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
            pub props: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MaterialPropertyBlock>>>,
            pub boundsMin: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
