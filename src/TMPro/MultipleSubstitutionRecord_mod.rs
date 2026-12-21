use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MultipleSubstitutionRecord")]
cordl_type! {
    #[il2cpp("TMPro", "MultipleSubstitutionRecord", feature = "TMPro+MultipleSubstitutionRecord")]
    struct MultipleSubstitutionRecord {
        fields {
            pub m_TargetGlyphID: u32,
            pub m_SubstituteGlyphIDs: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            inst fn get_substituteGlyphIDs() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_targetGlyphID() -> u32;
            inst fn set_substituteGlyphIDs(value: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn set_targetGlyphID(value: u32);
        }
    }
}
