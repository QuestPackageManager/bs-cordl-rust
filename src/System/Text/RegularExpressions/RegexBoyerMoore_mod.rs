use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexBoyerMoore")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexBoyerMoore", feature = "System+Text+RegularExpressions+RegexBoyerMoore")]
    class RegexBoyerMoore: __il::Il2CppObject {
        fields {
            pub Positive: __il::Gc<__il::Il2CppArray<i32>>,
            pub NegativeASCII: __il::Gc<__il::Il2CppArray<i32>>,
            pub NegativeUnicode: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub Pattern: __il::Gc<__il::Il2CppString>,
            pub LowASCII: i32,
            pub HighASCII: i32,
            pub RightToLeft: bool,
            pub CaseInsensitive: bool,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
        }
        methods {
            inst fn IsMatch(text: __il::Gc<__il::Il2CppString>, index: i32, beglimit: i32, endlimit: i32) -> bool;
            inst fn MatchPattern(text: __il::Gc<__il::Il2CppString>, index: i32) -> bool;
            ctor fn New(pattern: __il::Gc<__il::Il2CppString>, caseInsensitive: bool, rightToLeft: bool, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn Scan(text: __il::Gc<__il::Il2CppString>, index: i32, beglimit: i32, endlimit: i32) -> i32;
            inst fn _ctor(pattern: __il::Gc<__il::Il2CppString>, caseInsensitive: bool, rightToLeft: bool, culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
