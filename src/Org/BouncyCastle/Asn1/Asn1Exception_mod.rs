use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Exception")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Exception", feature = "Org+BouncyCastle+Asn1+Asn1Exception")]
    class Asn1Exception: crate::System::IO::IOException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
