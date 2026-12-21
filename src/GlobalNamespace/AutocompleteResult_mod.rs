use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AutocompleteResult")]
cordl_type! {
    #[il2cpp("", "AutocompleteResult", feature = "AutocompleteResult")]
    struct AutocompleteResult {
        fields {
            pub userWrittenCount: i32,
            pub matches: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub isValid: bool,
        }
    }
}
