use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShaderVariantsSO")]
cordl_type! {
    #[il2cpp("", "ShaderVariantsSO", feature = "ShaderVariantsSO")]
    class ShaderVariantsSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _shaderVariants: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant>>>,
        }
        types {
            #[cfg(feature = "ShaderVariantsSO+ShaderVariant")]
            pub ShaderVariant = crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant;
        }
        methods {
            inst fn Init(shaderVariants: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant>>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_shaderVariants() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant>>>;
        }
    }
}
#[cfg(feature = "cordl_class_ShaderVariantsSO+ShaderVariant")]
cordl_type! {
    #[il2cpp("", "ShaderVariantsSO/ShaderVariant", feature = "ShaderVariantsSO+ShaderVariant")]
    class ShaderVariantsSO_ShaderVariant: __il::Il2CppObject {
        fields {
            pub _variants: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant_Variant>>>,
            pub _shader: __il::Gc<crate::UnityEngine::Shader>,
        }
        types {
            #[cfg(feature = "ShaderVariantsSO+ShaderVariant+Variant")]
            pub Variant = crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant_Variant;
        }
        methods {
            ctor fn New(shader: __il::Gc<crate::UnityEngine::Shader>, variants: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant_Variant>>>);
            inst fn _ctor(shader: __il::Gc<crate::UnityEngine::Shader>, variants: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant_Variant>>>) = ".ctor";
            inst fn get_shader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_variants() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ShaderVariantsSO_ShaderVariant_Variant>>>;
        }
    }
}
#[cfg(feature = "cordl_class_ShaderVariantsSO+ShaderVariant+Variant")]
cordl_type! {
    #[il2cpp("", "ShaderVariantsSO/ShaderVariant/Variant", feature = "ShaderVariantsSO+ShaderVariant+Variant")]
    class ShaderVariantsSO_ShaderVariant_Variant: __il::Il2CppObject {
        fields {
            pub _passType: crate::UnityEngine::Rendering::PassType,
            pub _keywords: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(passType: crate::UnityEngine::Rendering::PassType, keywords: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(passType: crate::UnityEngine::Rendering::PassType, keywords: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_keywords() -> __il::Gc<__il::Il2CppString>;
            inst fn get_passType() -> crate::UnityEngine::Rendering::PassType;
        }
    }
}
