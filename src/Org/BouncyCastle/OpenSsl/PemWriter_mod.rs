use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+PemWriter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "PemWriter", feature = "Org+BouncyCastle+OpenSsl+PemWriter")]
    class PemWriter: crate::Org::BouncyCastle::Utilities::IO::Pem::PemWriter {
        methods {
            ctor fn New(writer: __il::Gc<crate::System::IO::TextWriter>);
            inst fn WriteObject_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = "WriteObject";
            inst fn WriteObject_Il2CppString_Il2CppArray_SecureRandom1(obj: __il::Gc<__il::Il2CppObject>, algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "WriteObject";
            inst fn _ctor(writer: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
        }
    }
}
