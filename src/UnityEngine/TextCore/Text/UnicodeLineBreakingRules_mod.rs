use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+UnicodeLineBreakingRules")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "UnicodeLineBreakingRules", feature = "UnityEngine+TextCore+Text+UnicodeLineBreakingRules")]
    class UnicodeLineBreakingRules: __il::Il2CppObject {
        fields {
            pub m_UnicodeLineBreakingRules: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_LeadingCharacters: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_FollowingCharacters: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_UseModernHangulLineBreakingRules: bool,
            pub m_LeadingCharactersLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub m_FollowingCharactersLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
        }
        methods {
            static fn GetCharacters(file: __il::Gc<crate::UnityEngine::TextAsset>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>;
            inst fn LoadLineBreakingRules();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_followingCharactersLookup() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>;
            inst fn get_leadingCharactersLookup() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>;
            inst fn get_useModernHangulLineBreakingRules() -> bool;
        }
    }
}
