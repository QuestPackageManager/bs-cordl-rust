use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderKeywordSet")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderKeywordSet", feature = "UnityEngine+Rendering+ShaderKeywordSet")]
    struct ShaderKeywordSet {
        fields {
            pub m_KeywordState: crate::System::IntPtr,
            pub m_Shader: crate::System::IntPtr,
            pub m_ComputeShader: crate::System::IntPtr,
            pub m_StateIndex: u64,
        }
        methods {
            inst fn CheckKeywordCompatible(keyword: crate::UnityEngine::Rendering::ShaderKeyword);
            static fn GetEnabledKeywords(state: crate::UnityEngine::Rendering::ShaderKeywordSet) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderKeyword>>;
            static fn GetEnabledKeywords_Injected(state: __il::ByRef<crate::UnityEngine::Rendering::ShaderKeywordSet>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderKeyword>>;
            inst fn IsEnabled(keyword: crate::UnityEngine::Rendering::ShaderKeyword) -> bool;
            static fn IsKeywordNameEnabled(state: crate::UnityEngine::Rendering::ShaderKeywordSet, name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsKeywordNameEnabled_Injected(state: __il::ByRef<crate::UnityEngine::Rendering::ShaderKeywordSet>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn ShaderKeywordComparer(kw1: crate::UnityEngine::Rendering::ShaderKeyword, kw2: crate::UnityEngine::Rendering::ShaderKeyword) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
