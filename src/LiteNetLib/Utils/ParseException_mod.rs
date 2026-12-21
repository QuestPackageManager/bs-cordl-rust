use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+ParseException")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "ParseException", feature = "LiteNetLib+Utils+ParseException")]
    class ParseException: crate::System::Exception {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
