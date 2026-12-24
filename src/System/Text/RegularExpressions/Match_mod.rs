use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Match")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Match", feature = "System+Text+RegularExpressions+Match")]
    class Match: crate::System::Text::RegularExpressions::Group {
        fields {
            pub _groupcoll: __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>,
            pub _regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>,
            pub _textbeg: i32,
            pub _textpos: i32,
            pub _textend: i32,
            pub _textstart: i32,
            pub _matches: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub _matchcount: __il::Gc<__il::Il2CppArray<i32>>,
            pub _balancing: bool,
        }
        methods {
            virtual(7) fn AddMatch(cap: i32, start: i32, len: i32);
            virtual(8) fn BalanceMatch(cap: i32);
            virtual(6) fn GroupToStringImpl(groupnum: i32) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            virtual(10) fn IsMatched(cap: i32) -> bool;
            inst fn LastGroupToStringImpl() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            virtual(11) fn MatchIndex(cap: i32) -> i32;
            virtual(12) fn MatchLength(cap: i32) -> i32;
            ctor fn New_1();
            ctor fn New_Regex_i32_Il2CppString_i32_i32_i32_0(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, capcount: i32, text: __il::Gc<__il::Il2CppString>, begpos: i32, len: i32, startpos: i32);
            inst fn NextMatch() -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            virtual(9) fn RemoveMatch(cap: i32);
            virtual(4) fn Reset(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, text: __il::Gc<__il::Il2CppString>, textbeg: i32, textend: i32, textstart: i32);
            virtual(13) fn Tidy(textpos: i32);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Regex_i32_Il2CppString_i32_i32_i32_0(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, capcount: i32, text: __il::Gc<__il::Il2CppString>, begpos: i32, len: i32, startpos: i32) = ".ctor";
            static fn get_Empty() -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            virtual(5) fn get_Groups() -> __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>;
        }
    }
}
