use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsProcessableByteArray")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsProcessableByteArray", feature = "Org+BouncyCastle+Cms+CmsProcessableByteArray")]
    class CmsProcessableByteArray: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsProcessable,
            crate::Org::BouncyCastle::Cms::CmsReadable,
        }
        fields {
            pub _cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(9) fn GetContent() -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_DerObjectIdentifier_Il2CppArray1(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(8) fn Write(zOut: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_DerObjectIdentifier_Il2CppArray1(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
