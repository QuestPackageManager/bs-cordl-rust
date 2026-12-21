use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+CodePointIndexer")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "CodePointIndexer", feature = "Mono+Globalization+Unicode+CodePointIndexer")]
    class CodePointIndexer: __il::Il2CppObject {
        fields {
            pub ranges: __il::Gc<__il::Il2CppArray<crate::Mono::Globalization::Unicode::CodePointIndexer_TableRange>>,
            pub TotalCount: i32,
            pub defaultIndex: i32,
            pub defaultCP: i32,
        }
        types {
            #[cfg(feature = "Mono+Globalization+Unicode+CodePointIndexer+TableRange")]
            pub TableRange = crate::Mono::Globalization::Unicode::CodePointIndexer_TableRange;
        }
        methods {
            ctor fn New(starts: __il::Gc<__il::Il2CppArray<i32>>, ends: __il::Gc<__il::Il2CppArray<i32>>, defaultIndex: i32, defaultCP: i32);
            inst fn ToIndex(cp: i32) -> i32;
            inst fn _ctor(starts: __il::Gc<__il::Il2CppArray<i32>>, ends: __il::Gc<__il::Il2CppArray<i32>>, defaultIndex: i32, defaultCP: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+CodePointIndexer+TableRange")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "CodePointIndexer/TableRange", feature = "Mono+Globalization+Unicode+CodePointIndexer+TableRange")]
    struct CodePointIndexer_TableRange {
        fields {
            pub Start: i32,
            pub End: i32,
            pub Count: i32,
            pub IndexStart: i32,
            pub IndexEnd: i32,
        }
        methods {
            inst fn _ctor(start: i32, end: i32, indexStart: i32) = ".ctor";
        }
    }
}
