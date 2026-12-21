use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexPrefix")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexPrefix", feature = "System+Text+RegularExpressions+RegexPrefix")]
    struct RegexPrefix {
        fields {
            pub _CaseInsensitive_k__BackingField: bool,
            pub _Prefix_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, ci: bool) = ".ctor";
            inst fn get_CaseInsensitive() -> bool;
            static fn get_Empty() -> crate::System::Text::RegularExpressions::RegexPrefix;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
