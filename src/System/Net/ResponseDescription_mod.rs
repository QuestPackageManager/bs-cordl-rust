use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ResponseDescription")]
cordl_type! {
    #[il2cpp("System.Net", "ResponseDescription", feature = "System+Net+ResponseDescription")]
    class ResponseDescription: __il::Il2CppObject {
        fields {
            pub Multiline: bool,
            pub Status: i32,
            pub StatusDescription: __il::Gc<__il::Il2CppString>,
            pub StatusBuffer: __il::Gc<crate::System::Text::StringBuilder>,
            pub StatusCodeString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_InvalidStatusCode() -> bool;
            inst fn get_PermanentFailure() -> bool;
            inst fn get_PositiveCompletion() -> bool;
            inst fn get_PositiveIntermediate() -> bool;
            inst fn get_TransientFailure() -> bool;
        }
    }
}
