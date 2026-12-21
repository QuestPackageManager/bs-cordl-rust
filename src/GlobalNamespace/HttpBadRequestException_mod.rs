use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HttpBadRequestException")]
cordl_type! {
    #[il2cpp("", "HttpBadRequestException", feature = "HttpBadRequestException")]
    class HttpBadRequestException: crate::System::Exception {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
