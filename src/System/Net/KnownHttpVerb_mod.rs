use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+KnownHttpVerb")]
cordl_type! {
    #[il2cpp("System.Net", "KnownHttpVerb", feature = "System+Net+KnownHttpVerb")]
    class KnownHttpVerb: __il::Il2CppObject {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub RequireContentBody: bool,
            pub ContentBodyNotAllowed: bool,
            pub ConnectRequest: bool,
            pub ExpectNoContentResponse: bool,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, requireContentBody: bool, contentBodyNotAllowed: bool, connectRequest: bool, expectNoContentResponse: bool);
            static fn Parse(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::KnownHttpVerb>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, requireContentBody: bool, contentBodyNotAllowed: bool, connectRequest: bool, expectNoContentResponse: bool) = ".ctor";
        }
    }
}
