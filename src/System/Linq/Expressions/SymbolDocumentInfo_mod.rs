use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+SymbolDocumentInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "SymbolDocumentInfo", feature = "System+Linq+Expressions+SymbolDocumentInfo")]
    class SymbolDocumentInfo: __il::Il2CppObject {
        fields {
            pub _FileName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn get_FileName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
