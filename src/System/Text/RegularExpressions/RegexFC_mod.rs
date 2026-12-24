use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexFC")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexFC", feature = "System+Text+RegularExpressions+RegexFC")]
    class RegexFC: __il::Il2CppObject {
        fields {
            pub _cc: __il::Gc<crate::System::Text::RegularExpressions::RegexCharClass>,
            pub _nullable: bool,
            pub _CaseInsensitive_k__BackingField: bool,
        }
        methods {
            inst fn AddFC(fc: __il::Gc<crate::System::Text::RegularExpressions::RegexFC>, concatenate: bool) -> bool;
            inst fn GetFirstChars(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Il2CppChar__cordl_bool__cordl_bool__cordl_bool1(ch: __il::Il2CppChar, _cordl_not: bool, nullable: bool, caseInsensitive: bool);
            ctor fn New_Il2CppString__cordl_bool__cordl_bool2(charClass: __il::Gc<__il::Il2CppString>, nullable: bool, caseInsensitive: bool);
            ctor fn New__cordl_bool0(nullable: bool);
            inst fn _ctor_Il2CppChar__cordl_bool__cordl_bool__cordl_bool1(ch: __il::Il2CppChar, _cordl_not: bool, nullable: bool, caseInsensitive: bool) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool__cordl_bool2(charClass: __il::Gc<__il::Il2CppString>, nullable: bool, caseInsensitive: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(nullable: bool) = ".ctor";
            inst fn get_CaseInsensitive() -> bool;
            inst fn set_CaseInsensitive(value: bool);
        }
    }
}
