use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+ExclusiveReference")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "ExclusiveReference", feature = "System+Text+RegularExpressions+ExclusiveReference")]
    class ExclusiveReference: __il::Il2CppObject {
        fields {
            pub _ref: __il::Gc<crate::System::Text::RegularExpressions::RegexRunner>,
            pub _obj: __il::Gc<crate::System::Text::RegularExpressions::RegexRunner>,
            pub _locked: i32,
        }
        methods {
            inst fn Get() -> __il::Gc<crate::System::Text::RegularExpressions::RegexRunner>;
            ctor fn New();
            inst fn Release(obj: __il::Gc<crate::System::Text::RegularExpressions::RegexRunner>);
            inst fn _ctor() = ".ctor";
        }
    }
}
