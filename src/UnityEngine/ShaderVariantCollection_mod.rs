use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ShaderVariantCollection")]
cordl_type! {
    #[il2cpp("UnityEngine", "ShaderVariantCollection", feature = "UnityEngine+ShaderVariantCollection")]
    class ShaderVariantCollection: crate::UnityEngine::Object, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+ShaderVariantCollection+ShaderVariant")]
            pub ShaderVariant = crate::UnityEngine::ShaderVariantCollection_ShaderVariant;
        }
        methods {
            inst fn Add(variant: crate::UnityEngine::ShaderVariantCollection_ShaderVariant) -> bool;
            inst fn AddVariant(shader: __il::Gc<crate::UnityEngine::Shader>, passType: crate::UnityEngine::Rendering::PassType, keywords: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            static fn AddVariant_Injected(_unity_self: crate::System::IntPtr, shader: crate::System::IntPtr, passType: crate::UnityEngine::Rendering::PassType, keywords: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            static fn Internal_Create(svc: __il::Gc<crate::UnityEngine::ShaderVariantCollection>);
            ctor fn New();
            inst fn WarmUpProgressively(variantCount: i32) -> bool;
            static fn WarmUpProgressively_Injected(_unity_self: crate::System::IntPtr, variantCount: i32) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_isWarmedUp() -> bool;
            static fn get_isWarmedUp_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_variantCount() -> i32;
            static fn get_variantCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_warmedUpVariantCount() -> i32;
            static fn get_warmedUpVariantCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ShaderVariantCollection+ShaderVariant")]
cordl_type! {
    #[il2cpp("UnityEngine", "ShaderVariantCollection/ShaderVariant", feature = "UnityEngine+ShaderVariantCollection+ShaderVariant")]
    struct ShaderVariantCollection_ShaderVariant {
        fields {
            pub shader: __il::Gc<crate::UnityEngine::Shader>,
            pub passType: crate::UnityEngine::Rendering::PassType,
            pub keywords: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn _ctor(shader: __il::Gc<crate::UnityEngine::Shader>, passType: crate::UnityEngine::Rendering::PassType, keywords: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
