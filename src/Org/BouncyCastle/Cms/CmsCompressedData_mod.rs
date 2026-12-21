use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsCompressedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsCompressedData", feature = "Org+BouncyCastle+Cms+CmsCompressedData")]
    class CmsCompressedData: __il::Il2CppObject {
        fields {
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
        }
        methods {
            inst fn GetContent_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetContent";
            inst fn GetContent_i32_1(limit: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetContent";
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_Il2CppArray0(compressedData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(compressedDataStream: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_Il2CppArray0(compressedData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(compressedDataStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_ContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
        }
    }
}
