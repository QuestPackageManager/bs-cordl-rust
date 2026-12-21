use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+LigatureSubstitutionRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "LigatureSubstitutionRecord", feature = "UnityEngine+TextCore+LowLevel+LigatureSubstitutionRecord")]
    struct LigatureSubstitutionRecord {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>,
        }
        fields {
            pub m_ComponentGlyphIDs: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_LigatureGlyphID: u32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LigatureSubstitutionRecord0(other: crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_componentGlyphIDs() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_ligatureGlyphID() -> u32;
            static fn op_Equality(lhs: crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord, rhs: crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord) -> bool;
            inst fn set_componentGlyphIDs(value: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn set_ligatureGlyphID(value: u32);
        }
    }
}
