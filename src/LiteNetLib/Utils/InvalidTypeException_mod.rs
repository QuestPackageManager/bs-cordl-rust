use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+InvalidTypeException")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "InvalidTypeException", feature = "LiteNetLib+Utils+InvalidTypeException")]
    class InvalidTypeException: crate::System::ArgumentException {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
