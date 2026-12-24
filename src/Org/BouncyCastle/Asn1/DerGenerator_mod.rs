use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerGenerator", feature = "Org+BouncyCastle+Asn1+DerGenerator")]
    class DerGenerator: crate::Org::BouncyCastle::Asn1::Asn1Generator, contract = DerGenerator_Methods {
        fields {
            pub _tagged: bool,
            pub _isExplicit: bool,
            pub _tagNo: i32,
        }
        methods {
            ctor fn New_Stream0(outStream: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool);
            static fn WriteDerEncoded_Stream_i32_Il2CppArray0(outStream: __il::Gc<crate::System::IO::Stream>, tag: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "WriteDerEncoded";
            static fn WriteDerEncoded_Stream_i32_Stream2(outStr: __il::Gc<crate::System::IO::Stream>, tag: i32, inStr: __il::Gc<crate::System::IO::Stream>) = "WriteDerEncoded";
            inst fn WriteDerEncoded_i32_Il2CppArray1(tag: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "WriteDerEncoded";
            static fn WriteLength(outStr: __il::Gc<crate::System::IO::Stream>, length: i32);
            inst fn _ctor_Stream0(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(outStream: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool) = ".ctor";
        }
    }
}
