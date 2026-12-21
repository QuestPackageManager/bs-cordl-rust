use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerObjectIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerObjectIdentifier", feature = "Org+BouncyCastle+Asn1+DerObjectIdentifier")]
    class DerObjectIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub identifier: __il::Gc<__il::Il2CppString>,
            pub body: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            LONG_LIMIT: i64 = 72057594037927808i64;
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(9) fn Branch(branchID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn DoOutput(bOut: __il::Gc<crate::System::IO::MemoryStream>);
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromOctetString(enc: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn GetBody() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier> = "GetInstance";
            static fn IsValidBranchID(branchID: __il::Gc<__il::Il2CppString>, start: i32) -> bool;
            static fn IsValidIdentifier(identifier: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MakeOidStringFromBytes(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_DerObjectIdentifier_Il2CppString1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, branchID: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppArray2(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString0(identifier: __il::Gc<__il::Il2CppString>);
            virtual(10) fn On(stem: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteField_BigInteger1(outputStream: __il::Gc<crate::System::IO::Stream>, fieldValue: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "WriteField";
            inst fn WriteField_i64_0(outputStream: __il::Gc<crate::System::IO::Stream>, fieldValue: i64) = "WriteField";
            inst fn _ctor_DerObjectIdentifier_Il2CppString1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, branchID: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppArray2(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString0(identifier: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
