use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexRunnerFactory")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexRunnerFactory", feature = "System+Text+RegularExpressions+RegexRunnerFactory")]
    class RegexRunnerFactory: __il::Il2CppObject, contract = RegexRunnerFactory_Methods {
        methods {
            abstract(4) fn CreateInstance() -> __il::Gc<crate::System::Text::RegularExpressions::RegexRunner>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
