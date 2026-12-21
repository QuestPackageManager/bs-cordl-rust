use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerExternal")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerExternal", feature = "Org+BouncyCastle+Asn1+DerExternal")]
    class DerExternal: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub directReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub indirectReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub dataValueDescriptor: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
            pub encoding: i32,
            pub externalContent: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn GetObjFromVector(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            ctor fn New_Asn1EncodableVector0(vector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_DerObjectIdentifier_DerInteger_Asn1Object_DerTaggedObject1(directReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, indirectReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, dataValueDescriptor: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, externalData: __il::Gc<crate::Org::BouncyCastle::Asn1::DerTaggedObject>);
            ctor fn New_DerObjectIdentifier_DerInteger_Asn1Object_i32_Asn1Object2(directReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, indirectReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, dataValueDescriptor: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, encoding: i32, externalData: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            static fn WriteEncodable(ms: __il::Gc<crate::System::IO::MemoryStream>, e: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn _ctor_Asn1EncodableVector0(vector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerInteger_Asn1Object_DerTaggedObject1(directReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, indirectReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, dataValueDescriptor: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, externalData: __il::Gc<crate::Org::BouncyCastle::Asn1::DerTaggedObject>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerInteger_Asn1Object_i32_Asn1Object2(directReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, indirectReference: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, dataValueDescriptor: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, encoding: i32, externalData: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn get_DataValueDescriptor() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_DirectReference() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Encoding() -> i32;
            inst fn get_ExternalContent() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_IndirectReference() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn set_DataValueDescriptor(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            inst fn set_DirectReference(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn set_Encoding(value: i32);
            inst fn set_ExternalContent(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            inst fn set_IndirectReference(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
        }
    }
}
