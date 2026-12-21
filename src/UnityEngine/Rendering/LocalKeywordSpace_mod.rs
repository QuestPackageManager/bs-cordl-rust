use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LocalKeywordSpace")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LocalKeywordSpace", feature = "UnityEngine+Rendering+LocalKeywordSpace")]
    struct LocalKeywordSpace {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::LocalKeywordSpace>,
        }
        fields {
            pub m_KeywordSpace: crate::System::IntPtr,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LocalKeywordSpace1(rhs: crate::UnityEngine::Rendering::LocalKeywordSpace) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetKeywordCount() -> u32;
            inst fn GetKeywords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::LocalKeyword>>;
            inst fn get_keywordCount() -> u32;
            inst fn get_keywords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::LocalKeyword>>;
            static fn op_Equality(lhs: crate::UnityEngine::Rendering::LocalKeywordSpace, rhs: crate::UnityEngine::Rendering::LocalKeywordSpace) -> bool;
        }
    }
}
