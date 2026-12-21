use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+MultipleSubstitutionRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "MultipleSubstitutionRecord", feature = "UnityEngine+TextCore+LowLevel+MultipleSubstitutionRecord")]
    struct MultipleSubstitutionRecord {
        fields {
            pub m_TargetGlyphID: u32,
            pub m_SubstituteGlyphIDs: __il::Gc<__il::Il2CppArray<u32>>,
        }
    }
}
