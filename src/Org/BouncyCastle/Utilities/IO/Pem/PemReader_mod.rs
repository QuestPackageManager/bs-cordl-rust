use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemReader")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemReader", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemReader")]
    class PemReader: __il::Il2CppObject {
        fields {
            pub reader: __il::Gc<crate::System::IO::TextReader>,
        }
        consts {
            BeginString: &'static str = "-----BEGIN ";
            EndString: &'static str = "-----END ";
        }
        methods {
            inst fn LoadObject(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
            ctor fn New(reader: __il::Gc<crate::System::IO::TextReader>);
            inst fn ReadPemObject() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
            inst fn _ctor(reader: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
            inst fn get_Reader() -> __il::Gc<crate::System::IO::TextReader>;
        }
    }
}
