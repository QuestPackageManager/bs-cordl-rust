use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriParser+BuiltInUriParser")]
cordl_type! {
    #[il2cpp("System", "UriParser/BuiltInUriParser", feature = "System+UriParser+BuiltInUriParser")]
    class UriParser_BuiltInUriParser: crate::System::UriParser {
        methods {
            ctor fn New(lwrCaseScheme: __il::Gc<__il::Il2CppString>, defaultPort: i32, syntaxFlags: crate::System::UriSyntaxFlags);
            inst fn _ctor(lwrCaseScheme: __il::Gc<__il::Il2CppString>, defaultPort: i32, syntaxFlags: crate::System::UriSyntaxFlags) = ".ctor";
        }
    }
}
