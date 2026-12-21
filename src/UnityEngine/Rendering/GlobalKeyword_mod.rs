use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GlobalKeyword")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GlobalKeyword", feature = "UnityEngine+Rendering+GlobalKeyword")]
    struct GlobalKeyword {
        fields {
            pub m_Index: u32,
        }
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::GlobalKeyword;
            static fn CreateGlobalKeyword(keyword: __il::Gc<__il::Il2CppString>);
            static fn CreateGlobalKeyword_Injected(keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetGlobalKeywordCount() -> u32;
            static fn GetGlobalKeywordIndex(keyword: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetGlobalKeywordIndex_Injected(keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> u32;
            static fn GetGlobalKeywordName(keywordIndex: u32) -> __il::Gc<__il::Il2CppString>;
            static fn GetGlobalKeywordName_Injected(keywordIndex: u32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
