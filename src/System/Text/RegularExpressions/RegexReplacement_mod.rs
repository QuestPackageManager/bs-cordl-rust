use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexReplacement")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexReplacement", feature = "System+Text+RegularExpressions+RegexReplacement")]
    class RegexReplacement: __il::Il2CppObject {
        fields {
            pub _strings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _rules: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _Pattern_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        consts {
            LastGroup: i32 = -3i32;
            LeftPortion: i32 = -1i32;
            RightPortion: i32 = -2i32;
            Specials: i32 = 4i32;
            WholeString: i32 = -4i32;
        }
        methods {
            static fn GetOrCreate(replRef: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>>>, replacement: __il::Gc<__il::Il2CppString>, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, capnames: __il::Gc<crate::System::Collections::Hashtable>, roptions: crate::System::Text::RegularExpressions::RegexOptions) -> __il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>;
            ctor fn New(rep: __il::Gc<__il::Il2CppString>, concat: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, _caps: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn Replace(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, input: __il::Gc<__il::Il2CppString>, count: i32, startat: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn ReplacementImpl(sb: __il::Gc<crate::System::Text::StringBuilder>, _cordl_match: __il::Gc<crate::System::Text::RegularExpressions::Match>);
            inst fn ReplacementImplRTL(al: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, _cordl_match: __il::Gc<crate::System::Text::RegularExpressions::Match>);
            inst fn _ctor(rep: __il::Gc<__il::Il2CppString>, concat: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, _caps: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn get_Pattern() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
