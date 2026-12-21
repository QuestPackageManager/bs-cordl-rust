use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+LigatureSubstitutionRecord")]
cordl_type! {
    #[il2cpp("TMPro", "LigatureSubstitutionRecord", feature = "TMPro+LigatureSubstitutionRecord")]
    struct LigatureSubstitutionRecord {
        fields {
            pub m_ComponentGlyphIDs: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_LigatureGlyphID: u32,
        }
        methods {
            inst fn get_componentGlyphIDs() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_ligatureGlyphID() -> u32;
            static fn op_Equality(lhs: crate::TMPro::LigatureSubstitutionRecord, rhs: crate::TMPro::LigatureSubstitutionRecord) -> bool;
            static fn op_Inequality(lhs: crate::TMPro::LigatureSubstitutionRecord, rhs: crate::TMPro::LigatureSubstitutionRecord) -> bool;
            inst fn set_componentGlyphIDs(value: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn set_ligatureGlyphID(value: u32);
        }
    }
}
