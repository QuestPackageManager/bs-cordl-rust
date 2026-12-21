use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+KerningTable")]
cordl_type! {
    #[il2cpp("TMPro", "KerningTable", feature = "TMPro+KerningTable")]
    class KerningTable: __il::Il2CppObject {
        fields {
            pub kerningPairs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::KerningPair>>>,
        }
        methods {
            inst fn AddGlyphPairAdjustmentRecord(first: u32, firstAdjustments: crate::TMPro::GlyphValueRecord_Legacy, second: u32, secondAdjustments: crate::TMPro::GlyphValueRecord_Legacy) -> i32;
            inst fn AddKerningPair_0() = "AddKerningPair";
            inst fn AddKerningPair_u32_u32_f32_1(first: u32, second: u32, offset: f32) -> i32 = "AddKerningPair";
            ctor fn New();
            inst fn RemoveKerningPair_i32_0(left: i32, right: i32) = "RemoveKerningPair";
            inst fn RemoveKerningPair_i32_1(index: i32) = "RemoveKerningPair";
            inst fn SortKerningPairs();
            inst fn _ctor() = ".ctor";
        }
    }
}
