use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Utilities+Asn1Dump")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Utilities", "Asn1Dump", feature = "Org+BouncyCastle+Asn1+Utilities+Asn1Dump")]
    class Asn1Dump: __il::Il2CppObject {
        consts {
            SampleSize: i32 = 32i32;
            Tab: &'static str = "    ";
        }
        methods {
            static fn AsString(indent: __il::Gc<__il::Il2CppString>, verbose: bool, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, buf: __il::Gc<crate::System::Text::StringBuilder>);
            static fn DumpAsString_Asn1Encodable1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<__il::Il2CppString> = "DumpAsString";
            static fn DumpAsString_Asn1Encodable__cordl_bool2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, verbose: bool) -> __il::Gc<__il::Il2CppString> = "DumpAsString";
            static fn DumpAsString_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "DumpAsString";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn calculateAscString(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> __il::Gc<__il::Il2CppString>;
            static fn dumpBinaryDataAsString(indent: __il::Gc<__il::Il2CppString>, bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn outputApplicationSpecific(_cordl_type: __il::Gc<__il::Il2CppString>, indent: __il::Gc<__il::Il2CppString>, verbose: bool, app: __il::Gc<crate::Org::BouncyCastle::Asn1::DerApplicationSpecific>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
