use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+MatchSparse")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "MatchSparse", feature = "System+Text+RegularExpressions+MatchSparse")]
    class MatchSparse: crate::System::Text::RegularExpressions::Match {
        fields {
            pub _caps: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            ctor fn New(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, caps: __il::Gc<crate::System::Collections::Hashtable>, capcount: i32, text: __il::Gc<__il::Il2CppString>, begpos: i32, len: i32, startpos: i32);
            inst fn _ctor(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, caps: __il::Gc<crate::System::Collections::Hashtable>, capcount: i32, text: __il::Gc<__il::Il2CppString>, begpos: i32, len: i32, startpos: i32) = ".ctor";
            virtual(5) fn get_Groups() -> __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>;
        }
    }
}
