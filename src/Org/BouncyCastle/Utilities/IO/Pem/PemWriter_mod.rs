use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemWriter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemWriter", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemWriter")]
    class PemWriter: __il::Il2CppObject {
        fields {
            pub writer: __il::Gc<crate::System::IO::TextWriter>,
            pub nlLength: i32,
            pub buf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        consts {
            LineLength: i32 = 64i32;
        }
        methods {
            inst fn GetOutputSize(obj: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> i32;
            ctor fn New(writer: __il::Gc<crate::System::IO::TextWriter>);
            inst fn WriteEncoded(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn WriteObject(objGen: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObjectGenerator>);
            inst fn WritePostEncapsulationBoundary(_cordl_type: __il::Gc<__il::Il2CppString>);
            inst fn WritePreEncapsulationBoundary(_cordl_type: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(writer: __il::Gc<crate::System::IO::TextWriter>) = ".ctor";
            inst fn get_Writer() -> __il::Gc<crate::System::IO::TextWriter>;
        }
    }
}
