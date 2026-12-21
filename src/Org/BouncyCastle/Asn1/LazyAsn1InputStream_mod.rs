use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+LazyAsn1InputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "LazyAsn1InputStream", feature = "Org+BouncyCastle+Asn1+LazyAsn1InputStream")]
    class LazyAsn1InputStream: crate::Org::BouncyCastle::Asn1::Asn1InputStream {
        methods {
            virtual(43) fn CreateDerSequence(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSequence>;
            virtual(44) fn CreateDerSet(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSet>;
            ctor fn New_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(inputStream: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
