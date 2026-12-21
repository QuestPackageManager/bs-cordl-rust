use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderKeyword")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderKeyword", feature = "UnityEngine+Rendering+ShaderKeyword")]
    struct ShaderKeyword {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Index: u32,
            pub m_IsLocal: bool,
            pub m_IsCompute: bool,
            pub m_IsValid: bool,
        }
        methods {
            static fn CreateGlobalKeyword(keyword: __il::Gc<__il::Il2CppString>);
            static fn CreateGlobalKeyword_Injected(keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetGlobalKeywordCount() -> u32;
            static fn GetGlobalKeywordIndex(keyword: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetGlobalKeywordIndex_Injected(keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> u32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(keywordName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
