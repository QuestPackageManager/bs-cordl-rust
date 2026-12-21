use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+ContractionComparer")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "ContractionComparer", feature = "Mono+Globalization+Unicode+ContractionComparer")]
    class ContractionComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>,
        }
        methods {
            inst fn Compare(c1: __il::Gc<crate::Mono::Globalization::Unicode::Contraction>, c2: __il::Gc<crate::Mono::Globalization::Unicode::Contraction>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
