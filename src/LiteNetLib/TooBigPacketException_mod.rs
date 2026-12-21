use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+TooBigPacketException")]
cordl_type! {
    #[il2cpp("LiteNetLib", "TooBigPacketException", feature = "LiteNetLib+TooBigPacketException")]
    class TooBigPacketException: crate::LiteNetLib::InvalidPacketException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
