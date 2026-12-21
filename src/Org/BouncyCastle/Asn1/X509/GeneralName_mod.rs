use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+GeneralName")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "GeneralName", feature = "Org+BouncyCastle+Asn1+X509+GeneralName")]
    class GeneralName: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
            pub tag: i32,
        }
        consts {
            DirectoryName: i32 = 4i32;
            DnsName: i32 = 2i32;
            EdiPartyName: i32 = 5i32;
            IPAddress: i32 = 7i32;
            OtherName: i32 = 0i32;
            RegisteredID: i32 = 8i32;
            Rfc822Name: i32 = 1i32;
            UniformResourceIdentifier: i32 = 6i32;
            X400Address: i32 = 3i32;
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(tagObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName> = "GetInstance";
            ctor fn New_Asn1Object_i32_1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, tag: i32);
            ctor fn New_X509Name0(directoryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            ctor fn New_i32_Asn1Encodable2(tag: i32, name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_Il2CppString3(tag: i32, name: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Object_i32_1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, tag: i32) = ".ctor";
            inst fn _ctor_X509Name0(directoryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable2(tag: i32, name: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_Il2CppString3(tag: i32, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn copyInts(parsedIp: __il::Gc<__il::Il2CppArray<i32>>, addr: __il::Gc<__il::Il2CppArray<u8>>, offSet: i32);
            inst fn get_Name() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_TagNo() -> i32;
            inst fn parseIPv4(ip: __il::Gc<__il::Il2CppString>, addr: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn parseIPv4Mask(mask: __il::Gc<__il::Il2CppString>, addr: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn parseIPv6(ip: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn parseMask(mask: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn toGeneralNameEncoding(ip: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
